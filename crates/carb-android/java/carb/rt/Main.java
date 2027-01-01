package carb.rt;
import android.animation.ValueAnimator;
import android.app.*;
import android.content.*;
import android.content.res.Configuration;
import android.graphics.Insets;
import android.graphics.PixelFormat;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.util.DisplayMetrics;
import android.view.*;
import java.util.*;
import java.util.concurrent.*;
/**
 * The window. Every callback of the system becomes calls to Rust; nothing is decided here. An exception is left to the
 * system: it writes the report and ends the process.
 */
public class Main extends Activity implements SurfaceHolder.Callback2, Choreographer.FrameCallback, View.OnApplyWindowInsetsListener {
    static final int FRAME = 1, DARK = 2, BACK = 4, TEXT = 8, RETYPE = 16, KEYS = 32, SAVE = 64, LINES = 128, MOVE = 256, COPY = 512, PASTE = 1024, KNOCK = 2048, OVER = 4096, GONE = 8192, WAKE = 16384;
    /** The thread that writes to the disk; there is none before something is to be written. */
    private static ExecutorService disk;
    /**
     * The window and the app, for the parts: there may be no window yet, or no longer. An app may have a second one, `over`
     * another app and without a page: Rust knows only one of them, the one that the person looks at.
     */
    public static Main on;
    static Main over;
    public static Application app;
    /** Something can be written in this app, something is kept by it: `cargo carb` says it to R8, and what is only for that is in no other. */
    static boolean writes, keeps, joined, small;
    /** The Java half of a part, where it has to hear of the window. */
    public interface Part {
        /** The window is in front, or no longer. */
        default void front(boolean is) {}
        /**
         * Another app has answered: each part hears every answer, and knows its own by the number it gave `goes`. The system
         * may have ended this app meanwhile: then it starts anew, and hears it after that.
         */
        default void answered(int code, int result, Intent data) {}
    }
    public static final List<Part> parts = new ArrayList<>();
    /** The one that Rust knows is in front. */
    private static boolean front;
    public static boolean isFront() { return front; }
    private boolean asked, seen;
    /** Since the window is seen, the keyboard was called. */
    boolean called;
    /** Its place for the picture, while there is one. */
    Surface place;
    private int wide, high;
    private int was;
    private Object back;
    private Ime ime;
    /** Of the window: whatever the system wants a view for. */
    private View view;
    private Keyboard keyboard;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        // a window that is made a second time gets the word it was once opened with again
        if (state != null) setIntent(new Intent());
        begin();
        app = getApplication();
        Rust.start(getFilesDir().getPath());
        Window w = getWindow();
        host(w);
        w.setDecorFitsSystemWindows(false);
        view = w.getDecorView();
        view.setOnApplyWindowInsetsListener(this);
        if (writes) {
            addContentView(ime = new Ime(this), new ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
            view.setWindowInsetsAnimationCallback(keyboard = new Keyboard(this));
        }
        was = DARK;
        env(getResources().getConfiguration());
    }
    private void begin() {
        if (over != null && on != null) { Rust.window(null, 0, 0); if (on == over) on.finish(); }
        on = this;
    }
    /** Another one has taken its place. */
    boolean away() { return on != this; }
    /** What Rust knew of another window is no longer so. */
    private void take() {
        if (!away()) return;
        begin();
        env(getResources().getConfiguration());
        window();
        safe(view.getRootWindowInsets());
    }
    private void window() { if (!away()) did(Rust.window(place, wide, high)); }
    /**
     * Where the picture lives: the window's own surface, one layer and nothing of Android's drawing in memory. Android 12
     * (31, 32) moves the keyboard over such a window with a transaction for frame number -1, reads that as the greatest
     * number there is, and waits for it for ever: the place is made and no keyboard comes. Android 13 has it right. A window
     * that Android draws takes another way there, so on 12 the picture lives in a view of one.
     */
    private void host(Window w) {
        if (this == over) w.setFormat(PixelFormat.TRANSLUCENT);
        if (Build.VERSION.SDK_INT != 31 && Build.VERSION.SDK_INT != 32) { w.takeSurface(this); return; }
        w.addFlags(WindowManager.LayoutParams.FLAG_HARDWARE_ACCELERATED);
        SurfaceView v = new SurfaceView(this);
        if (this == over) v.getHolder().setFormat(PixelFormat.TRANSLUCENT);
        v.getHolder().addCallback(this);
        setContentView(v);
    }
    static final Handler main = new Handler(Looper.getMainLooper());
    /** One for the app and none for a window: what waits for its time would hold a closed one in memory until then. */
    private static final Runnable news = () -> on.did(Rust.news());
    /** Somebody sets the clock while the app is looked at. */
    private final BroadcastReceiver clock = new BroadcastReceiver() { @Override public void onReceive(Context c, Intent i) { news.run(); } };
    @Override protected void onStart() {
        super.onStart();
        take();
        seen = true;
        IntentFilter f = new IntentFilter(Intent.ACTION_TIME_CHANGED);
        f.addAction(Intent.ACTION_TIMEZONE_CHANGED);
        registerReceiver(clock, f);
        env(getResources().getConfiguration());
        if (small && isInPictureInPictureMode()) front();
    }
    @Override protected void onResume() { super.onResume(); front(); }
    /** Two of them may be there side by side: then only this says which one the person looks at. */
    @Override public void onTopResumedActivityChanged(boolean top) { if (top) front(); }
    private void front() {
        boolean other = away();
        take();
        if (front && !other) return;
        front = true;
        for (int i = 0; i < parts.size(); i++) parts.get(i).front(true);
        did(Rust.seen(1));
        // that was the look they have asked for
        if (joined) Away.looked();
    }
    /**
     * The window has come to its place. While it was on its way, Android 11 may have shown the keyboard to the app that was there
     * before, and nobody sees it then: so whoever has called it calls once more.
     */
    @Override public void onEnterAnimationComplete() { if (writes && called && (was & TEXT) != 0) ime.come(); called = false; }
    /** In the corner of the screen a window is seen, though it is not in front. */
    @Override protected void onPause() { super.onPause(); if (!small || !isInPictureInPictureMode()) gone(); }
    private void gone() {
        if (away() || !front) return;
        front = false;
        Rust.seen(0);
        for (Part p : parts) p.front(false);
    }
    /** From here on the system may end the process without a word: what the person did is on the disk before that. */
    @Override protected void onStop() {
        super.onStop();
        if (small) gone();
        seen = called = false;
        unregisterReceiver(clock);
        if (keeps && disk != null && !away()) { Rust.save(); did(Rust.done()); Rust.save(); }
    }
    private void save() {
        boolean ok = Rust.save() != 0;
        runOnUiThread(() -> {
            on.did(Rust.done());
            if (!ok) view.postDelayed(() -> { if (on.seen) on.did(Rust.done()); }, 1100);
        });
    }
    /**
     * Opens a page of the system or of another app; `code` not below 0: it answers, see `Part`. False: there is none, it lets nobody
     * in, or was given too much; or this app has no window, for a widget or a notice has woken it.
     */
    public static boolean goes(Intent i, int code) { try { on.startActivityForResult(i, code); return true; } catch (RuntimeException e) { return false; } }
    @Override protected void onActivityResult(int code, int result, Intent data) { for (Part p : parts) p.answered(code, result, data); }
    /** What the app was opened with, a second time: whoever is in the corner of the screen was in front all the time, and is to look anew. */
    @Override protected void onNewIntent(Intent i) { setIntent(i); front = false; }
    /** A second name of the window, by which nobody but this app and the system for it can open it. */
    private static final String OWN = "carb.rt.Own";
    /** Opens the window with a word of our own, one that begins with `carb.`. */
    public static Intent own(Context c, String word) { return new Intent(word).setClassName(c, OWN); }
    /**
     * What the window was opened with; once, though an app brought back from the list of the last ones gets its old word again.
     * Any app can say any word, so none counts but where nobody else can open the window; those of other apps are called by the
     * name of the piece of the manifest that lets them in. Nothing else is asked of an intent before that, for anything may be
     * in there.
     */
    public Intent opened(String word) {
        Intent i = getIntent();
        // said once already
        if (i.getComponent() == null) return null;
        String by = i.getComponent().getClassName();
        if (!word.equals(this == over || by.equals(OWN) ? i.getAction() : by) || (i.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0) return null;
        setIntent(new Intent());
        return i;
    }
    @Override public void onConfigurationChanged(Configuration c) { super.onConfigurationChanged(c); env(c); }
    private void env(Configuration c) { if (!away()) did(env(this, c)); }
    static int env(Context in, Configuration c) {
        DisplayMetrics m = in.getResources().getDisplayMetrics();
        int night = (c.uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES ? 1 : 0, still = ValueAnimator.areAnimatorsEnabled() ? 0 : 2, bare = over != null && in == over ? 4 : 0;
        return Rust.env(Math.round(m.density * 256), Math.round(m.density * c.fontScale * 256), night | still | bare);
    }

    /** Carries out what Rust asks for. */
    public void did(int say) {
        if ((say & FRAME) != 0 && !asked) { asked = true; Choreographer.getInstance().postFrameCallback(this); }
        // the app wants to look again by then, though nothing happens
        if ((say & WAKE) != 0) { main.removeCallbacks(news); main.postDelayed(news, Rust.at(4)); }
        int changed = (say ^ was) & (DARK | BACK | TEXT | OVER);
        was = say;
        if ((changed & DARK) != 0) onWindowAttributesChanged(getWindow().getAttributes());
        if ((changed & BACK) != 0 && Build.VERSION.SDK_INT >= 33) back = Back.set(this, back);
        if (writes) writes(say, changed);
        if ((say & KNOCK) != 0) view.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS);
        if (keeps && (say & SAVE) != 0) { if (disk == null) disk = Executors.newSingleThreadExecutor(); disk.execute(this::save); }
    }
    private void writes(int say, int changed) {
        ime.lines = (say & LINES) != 0;
        if ((changed & TEXT) != 0) ime.show((say & TEXT) != 0);
        else {
            // a keyboard that was away is told by the system where the cursor was when the field was opened: it begins anew
            WindowInsets i = ime.getRootWindowInsets();
            boolean anew = (say & RETYPE) != 0 || (say & KEYS) != 0 && i != null && !i.isVisible(WindowInsets.Type.ime());
            if (anew || (say & MOVE) != 0) ime.sync(anew);
            if ((say & KEYS) != 0) ime.come();
        }
        if ((changed & OVER) != 0) ime.setPointerIcon(PointerIcon.getSystemIcon(this, (say & OVER) != 0 ? PointerIcon.TYPE_TEXT : PointerIcon.TYPE_DEFAULT));
        if ((say & (COPY | PASTE)) != 0) clip((say & COPY) != 0);
    }
    private void clip(boolean take) {
        ClipboardManager m = getSystemService(ClipboardManager.class);
        Object t;
        try {
            if (take) { m.setPrimaryClip(ClipData.newPlainText("", Rust.copied())); return; }
            ClipData c = m.getPrimaryClip();
            if (c == null || c.getItemCount() == 0) return;
            // what lies elsewhere stays there: `coerceToText` would read it from another app, however long that is and takes
            Object at = c.getItemAt(0).getUri();
            t = c.getItemAt(0).getText();
            if (t == null && at != null && !at.toString().startsWith("content:")) t = at;
        } catch (RuntimeException e) {
            // more than a megabyte the system does not carry: what was cut goes back to its place, for it is nowhere else
            if (!take) return;
            t = Rust.copied();
        }
        if (t != null) Rust.paste(t.toString());
        did(Rust.done());
    }
    @Override public void doFrame(long nanos) { asked = false; if (!away()) did(Rust.frame(nanos)); }

    @Override public void surfaceCreated(SurfaceHolder h) {}
    @Override public void surfaceChanged(SurfaceHolder h, int format, int w, int t) { place = h.getSurface(); wide = w; high = t; window(); }
    @Override public void surfaceRedrawNeeded(SurfaceHolder h) { if (!away()) did(Rust.redraw()); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { place = null; window(); }

    @Override public WindowInsets onApplyWindowInsets(View v, WindowInsets i) { if (!writes || !keyboard.moves) safe(i); return WindowInsets.CONSUMED; }
    /** A window that is gone has none, and Android 11 ends the way of the keyboard after that. */
    private void safe(WindowInsets i) {
        if (away() || i == null) return;
        Insets s = i.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
        // a finger does something to three buttons, and nothing to a thin line
        did(Rust.safe(s.top, s.right, s.bottom, s.left, i.getInsets(WindowInsets.Type.tappableElement()).bottom != 0));
    }
    /** The keyboard comes and goes over many frames, and the screen goes with it. */
    private static final class Keyboard extends WindowInsetsAnimation.Callback {
        private final Main on;
        boolean moves;
        Keyboard(Main on) { super(DISPATCH_MODE_STOP); this.on = on; }
        @Override public void onPrepare(WindowInsetsAnimation a) { moves = true; }
        @Override public WindowInsets onProgress(WindowInsets i, List<WindowInsetsAnimation> all) { on.safe(i); return i; }
        @Override public void onEnd(WindowInsetsAnimation a) { moves = false; on.safe(on.view.getRootWindowInsets()); }
    }

    /** Every sample the glass took, each with its own time. */
    @Override public boolean dispatchTouchEvent(MotionEvent e) {
        int a = e.getActionMasked(), i = e.getActionIndex(), n = i + 1, h = e.getHistorySize();
        if (away()) return true;
        int kind = 3;
        // a palm is taken back, not lifted
        if (a == MotionEvent.ACTION_UP || a == MotionEvent.ACTION_POINTER_UP) kind = (e.getFlags() & 0x20) != 0 ? 3 : 1;
        else if (a == MotionEvent.ACTION_MOVE) { kind = 2; i = 0; n = e.getPointerCount(); }
        else if (a != MotionEvent.ACTION_CANCEL) kind = e.getToolType(i) != MotionEvent.TOOL_TYPE_MOUSE ? 0 : (e.getButtonState() & MotionEvent.BUTTON_SECONDARY) != 0 ? 6 : (e.getMetaState() & KeyEvent.META_SHIFT_ON) != 0 ? 5 : 4;
        for (int j = 0; j <= h; j++) for (int k = i; k < n; k++) {
            boolean was = j < h;
            Rust.touch(kind, a == MotionEvent.ACTION_CANCEL ? -1 : e.getPointerId(k), was ? e.getHistoricalX(k, j) : e.getX(k), was ? e.getHistoricalY(k, j) : e.getY(k), was ? e.getHistoricalEventTime(j) : e.getEventTime());
        }
        did(Rust.done());
        quick(a);
        return true;
    }
    /**
     * While a finger is on the glass, and so long after it, the window asks for the screen as quick as the person allows:
     * some phones show sixty pictures a second to all who do not ask. One that rests asks for nothing and spares the battery.
     */
    private static final int AFTER = 3000;
    /** When the last finger left the glass; while one is there, never. */
    private long left;
    private void quick(int a) {
        if (a == MotionEvent.ACTION_UP || a == MotionEvent.ACTION_CANCEL) left = SystemClock.uptimeMillis();
        if (a != MotionEvent.ACTION_DOWN) return;
        left = Long.MAX_VALUE;
        if (getWindow().getAttributes().preferredDisplayModeId != 0) return;
        Display.Mode now = getDisplay().getMode(), top = now;
        boolean other = false;
        for (Display.Mode m : getDisplay().getSupportedModes()) if (m.getPhysicalWidth() == now.getPhysicalWidth() && m.getPhysicalHeight() == now.getPhysicalHeight()) {
            other |= m.getRefreshRate() != now.getRefreshRate();
            if (m.getRefreshRate() > top.getRefreshRate()) top = m;
        }
        if (other) { rate(top.getModeId()); calm(); }
    }
    private void calm() {
        long rests = left == Long.MAX_VALUE ? 0 : SystemClock.uptimeMillis() - left;
        if (rests < AFTER) view.postDelayed(this::calm, AFTER - rests); else rate(0);
    }
    private void rate(int mode) {
        WindowManager.LayoutParams a = getWindow().getAttributes();
        a.preferredDisplayModeId = mode;
        getWindow().setAttributes(a);
    }
    /** With every word to the window Android 11 forgets what it was told of the bars: how light they are, and when they come back. */
    @Override public void onWindowAttributesChanged(WindowManager.LayoutParams a) {
        super.onWindowAttributesChanged(a);
        if (view == null) return;
        WindowInsetsController c = view.getWindowInsetsController();
        c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        int light = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
        c.setSystemBarsAppearance((was & DARK) != 0 ? 0 : light, light);
    }
    @Override public boolean dispatchGenericMotionEvent(MotionEvent e) {
        int a = e.getActionMasked();
        if (away()) return true;
        if (a == MotionEvent.ACTION_HOVER_MOVE || a == MotionEvent.ACTION_HOVER_ENTER) Rust.mouse(1, e.getX(), e.getY());
        else if (a == MotionEvent.ACTION_HOVER_EXIT) Rust.mouse(0, 0, 0);
        else if (a == MotionEvent.ACTION_SCROLL) {
            float one = ViewConfiguration.get(this).getScaledVerticalScrollFactor(), to = e.getAxisValue(MotionEvent.AXIS_HSCROLL) * one, by = -e.getAxisValue(MotionEvent.AXIS_VSCROLL) * one;
            boolean side = (e.getMetaState() & KeyEvent.META_SHIFT_ON) != 0; // with `Shift` a wheel goes to the side
            Rust.wheel(e.getX(), e.getY(), side ? by : to, side ? 0 : by, (e.getMetaState() & KeyEvent.META_CTRL_ON) != 0);
        }
        else return super.dispatchGenericMotionEvent(e);
        did(Rust.done());
        return true;
    }
    /** An accent that waits for its letter. */
    private int accent;
    @Override public boolean dispatchKeyEvent(KeyEvent e) {
        int k = e.getKeyCode(), c = e.getUnicodeChar();
        if (e.getAction() != KeyEvent.ACTION_DOWN || k == KeyEvent.KEYCODE_BACK) return super.dispatchKeyEvent(e);
        if ((c & KeyCharacterMap.COMBINING_ACCENT) != 0) { accent = c & KeyCharacterMap.COMBINING_ACCENT_MASK; return true; }
        if (accent != 0 && c != 0) { int both = KeyCharacterMap.getDeadChar(accent, c); accent = 0; if (both != 0) c = both; }
        return key(k, c, e.getMetaState()) || super.dispatchKeyEvent(e);
    }
    boolean key(int k, int c, int held) { if (away()) return false; boolean used = Rust.key(k, c, held) != 0; did(Rust.done()); return used; }
    private boolean back() { return key(KeyEvent.KEYCODE_BACK, 0, 0); }
    @Override public void onBackPressed() { if (!back()) super.onBackPressed(); }
    /** Since Android 13 the system asks beforehand, and shows where "back" leads if the app does not want it. */
    private static final class Back {
        static Object set(Main on, Object old) {
            if (old == null) { android.window.OnBackInvokedCallback c = on::back; on.getOnBackInvokedDispatcher().registerOnBackInvokedCallback(0, c); return c; }
            on.getOnBackInvokedDispatcher().unregisterOnBackInvokedCallback((android.window.OnBackInvokedCallback) old);
            return null;
        }
    }
}
