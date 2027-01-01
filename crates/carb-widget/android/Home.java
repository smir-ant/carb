package carb.widget;
import android.app.*;
import android.appwidget.*;
import android.content.*;
import android.graphics.drawable.Icon;
import android.net.Uri;
import android.os.*;
import android.text.format.DateUtils;
import android.view.View;
import android.widget.RemoteViews;
import java.time.*;
import java.util.*;
import java.util.concurrent.*;
import carb.rt.*;
/**
 * The home screen wants pictures: `want` writes down which, `next`, `of`, `is` and `put` hand them out to Rust one by one. What
 * would look as it did when it was painted last is not painted (`same`).
 */
public final class Home extends BroadcastReceiver {
    /** What was tapped, by its name in Rust, and that it wants the window; whose strips, and of which side of the phone. */
    static final String AT = "carb.at", OPENS = "carb.opens", LIES = "carb.lies";
    /** A picture: whose, how large, in the dark, of a phone that lies on its side, the last one of this widget; and whether what moves in
     *  it is wanted, 1, or the rest, 2. */
    private static final class Want { int id, w, h, asks; boolean dark, lies, last; Side of; }
    /** Both pictures of a side of the phone go into one, and those of what moves there strip by strip. */
    private static final class Side {
        RemoteViews all;
        ArrayList<RemoteViews> strips = new ArrayList<>();
        /** What they weigh. */
        int weighs;
        /** The pictures of the strips by how they look: those of the last time, and those that are there now. */
        Map<Long, Icon> had, has = new HashMap<>();
    }
    /** What each side of each widget was made of last. */
    private static final Map<List<Integer>, Map<Long, Icon>> had = new HashMap<>();
    /** Of one widget all that belongs together. */
    private static final ArrayDeque<Want[]> wants = new ArrayDeque<>();
    private static Want[] all;
    private static Want now;
    /** How each widget looked when it was painted last, and from when on it is not right any more: its clock is at its end, or the day is. */
    private static final Map<Integer, Long> looks = new HashMap<>();
    private static final Map<Integer, Long> then = new HashMap<>();
    /** Since Android 12 a list comes with the widget; before, a service gives it. */
    private static final boolean LISTS = Build.VERSION.SDK_INT > 30;
    private static RemoteViews stands;

    @Override public void onReceive(Context c, Intent i) {
        int[] at = i.getIntArrayExtra(AT);
        // whoever shows the widget may add to what a strip says
        if (at != null && at.length != 3) at = null;
        if (i.getBooleanExtra(OPENS, false)) { c.startActivity(window(c, at).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)); return; }
        Away.start(c);
        if (at != null) tapped(at[0], at[1], at[2]);
        // the system asks for all of it, or the time has come
        else if (!AppWidgetManager.ACTION_APPWIDGET_OPTIONS_CHANGED.equals(i.getAction())) looks.clear();
        want();
    }
    @Called static int begin() {
        Main.parts.add(new Main.Part() {
            @Override public void front(boolean is) {
                if (!is) { want(); return; }
                Intent i = Main.on.opened(AT);
                if (i == null) return;
                int[] at = i.getIntArrayExtra(AT);
                tapped(at[0], at[1], at[2]);
            }
        });
        return 0;
    }
    /** To Android two of these are one and the same if only what they carry differs. */
    private static Uri name(int[] at) { return Uri.parse("carb:" + Arrays.toString(at)); }
    /** `null`: nothing of it was tapped, only itself. Else what is to be done is done over the home screen. */
    private static Intent window(Context c, int[] at) { return at == null ? new Intent(c, Main.class) : new Intent(AT, name(at), c, Over.class).putExtra(AT, at); }
    private static ComponentName me() { return new ComponentName(Main.app, Home.class); }
    private static void want() { want(0, false, null); if (!wants.isEmpty()) Away.did(woke()); }
    /** What moves in the widget `id`; from another thread. */
    static RemoteViews[] strips(int id, boolean lies) {
        FutureTask<RemoteViews[]> t = new FutureTask<>(() -> {
            Side s = new Side();
            want(id, lies, s);
            Away.did(woke());
            return s.strips.toArray(new RemoteViews[0]);
        });
        new Handler(Looper.getMainLooper()).post(t);
        try { return t.get(5, TimeUnit.SECONDS); } catch (ExecutionException | InterruptedException | TimeoutException e) { return new RemoteViews[0]; }
    }
    /** `only`: of this widget and this side what moves, or all of all. */
    private static void want(int id, boolean lies, Side only) {
        AppWidgetManager m = AppWidgetManager.getInstance(Main.app);
        // a television has no home screen for it
        if (m == null) return;
        float dp = Main.app.getResources().getDisplayMetrics().density;
        int[] ids = only != null ? new int[] { id } : m.getAppWidgetIds(me());
        if (only == null) {
            // of one that the person has thrown away nothing stays
            Set<Integer> there = new HashSet<>();
            for (int one : ids) there.add(one);
            looks.keySet().retainAll(there);
            then.keySet().retainAll(there);
            had.keySet().removeIf(k -> !there.contains(k.get(0)));
        }
        for (int one : ids) {
            Bundle o = m.getAppWidgetOptions(one);
            AppWidgetProviderInfo p = m.getAppWidgetInfo(one);
            float[] s = { o.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH), o.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT), o.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_WIDTH), o.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT) };
            for (int i = 0; i < 4; i++) if (s[i] <= 0 && p != null) s[i] = (i % 2 == 0 ? p.minWidth : p.minHeight) / dp;
            List<Want> a = new ArrayList<>();
            for (int k = 0; k < 4; k += 2) {
                // on many home screens it is the same on a phone that lies on its side: they do not turn
                if (only != null ? lies != (k > 0) : k > 0 && s[2] == s[0] && s[3] == s[1]) continue;
                Side of = only != null ? only : new Side();
                of.had = had.getOrDefault(Arrays.asList(one, k), of.has);
                for (int d = 0; d < 2; d++) {
                    Want w = new Want();
                    a.add(w);
                    w.id = one; w.lies = k > 0; w.dark = d > 0; w.of = of; w.asks = only != null ? 1 : LISTS ? 3 : 2;
                    w.w = Math.max(1, Math.round(s[k] * dp)); w.h = Math.max(1, Math.round(s[k + 1] * dp));
                }
            }
            a.get(a.size() - 1).last = true;
            wants.add(a.toArray(new Want[0]));
        }
    }
    /** The next widget: how many pictures it wants; and from now on it is about this one of them. */
    @Called static int next() { all = wants.poll(); return all == null ? 0 : all.length; }
    @Called static int of(int n) { now = all[n]; return 0; }
    /** So it would look now. A service that asks for what moves is told in any case. */
    @Called static int same(int a, int b) {
        Long look = (long) a << 32 | b & 0xffffffffL;
        return now.asks != 1 && look.equals(looks.put(now.id, look)) && System.currentTimeMillis() < then.getOrDefault(now.id, 0L) ? 1 : 0;
    }
    @Called static int is(int what) {
        switch (what) {
            case 0: return now.w;
            case 1: return now.h;
            case 2: return now.dark ? 1 : 0;
            case 3: return Math.round(Main.app.getResources().getDisplayMetrics().density * 256);
            case 5: return now.asks;
            case 6: return now.id * 2 + (now.lies ? 1 : 0);
            default: return Math.round(Main.app.getResources().getDisplayMetrics().density * 256 * Main.app.getResources().getConfiguration().fontScale);
        }
    }
    private static RemoteViews made(int layout) { return new RemoteViews(Main.app.getPackageName(), layout); }
    /** All that goes to the home screen at once may weigh 1 MB, or the app falls. What moves gets so much of that for either side of
     *  the phone, and the rest of it is in the app. A file of more than 16 KB comes beside what is sent and weighs nothing there: so
     *  one that is not small is made as long as that. */
    private static final int ROOM = 1 << 18;
    private static byte[] beside(byte[] png) { return png.length > 2048 && png.length <= 1 << 14 ? Arrays.copyOf(png, (1 << 14) + 1) : png; }
    /** As a file: the system has no more than one and a half screens of room for points, and of a list it cuts off the rest. */
    private static Icon icon(byte[] png) { png = beside(png); return Icon.createWithData(png, 0, png.length); }
    /** Their numbers go on one by one, as their names do: else there are two cases 0 here, and nobody compiles that. */
    static { switch (0) { case 0: case R.id.around63 - R.id.around00 == 63 && R.id.place63 - R.id.place00 == 63 ? 1 : 0: } }
    /**
     * What answers a finger over a picture, as `tells` in Rust says it: how many places are there, and of each that means something its
     * number, how far it is from the four sides, whether it wants the window, its name.
     */
    private static void places(RemoteViews v, int[] all, boolean moves) {
        Context c = Main.app;
        int f = PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT;
        long is = 0;
        for (int i = 1; i < all.length; i += 9) {
            int it = R.id.place00 + all[i];
            int[] at = Arrays.copyOfRange(all, i + 6, i + 9);
            boolean opens = all[i + 5] != 0;
            is |= 1L << all[i];
            v.setViewPadding(R.id.around00 + all[i], all[i + 1], all[i + 2], all[i + 3], all[i + 4]);
            if (moves) v.setOnClickFillInIntent(it, new Intent().putExtra(AT, at).putExtra(OPENS, opens));
            else v.setOnClickPendingIntent(it, opens ? PendingIntent.getActivity(c, 0, window(c, at), f) : PendingIntent.getBroadcast(c, 0, new Intent(null, name(at), c, Home.class).putExtra(AT, at), f));
        }
        for (int i = 0; i < all[0]; i++) v.setViewVisibility(R.id.around00 + i, (is >> i & 1) == 0 ? View.GONE : View.VISIBLE);
    }
    private static long look(int a, int b) { return (long) a << 32 | b & 0xffffffffL; }
    /** There is a picture of a strip that looks so. */
    @Called static int has(int a, int b) { return now.of.has.containsKey(look(a, b)) || now.of.had.containsKey(look(a, b)) ? 1 : 0; }
    @Called static int keep(int a, int b, byte[] png) { now.of.has.put(look(a, b), icon(png)); return 0; }
    /** How it looks by day and by night. Gives 1 when there is room for no other; that there is more is said by one that comes
     *  nevertheless. */
    @Called static int strip(int a, int b, int c, int d, int[] places) {
        Side s = now.of;
        RemoteViews v = made(places[0] > 8 ? R.layout.widget_strip_many : R.layout.widget_strip);
        v.setImageViewIcon(R.id.light, s.has.computeIfAbsent(look(a, b), s.had::get));
        v.setImageViewIcon(R.id.dark, s.has.computeIfAbsent(look(c, d), s.had::get));
        places(v, places, true);
        v.setOnClickFillInIntent(R.id.strip, new Intent().putExtra(OPENS, true));
        s.strips.add(v);
        had.put(Arrays.asList(now.id, now.lies ? 2 : 0), s.has);
        Parcel p = Parcel.obtain();
        v.writeToParcel(p, 0);
        s.weighs += p.dataSize();
        p.recycle();
        return s.weighs < ROOM ? 0 : 1;
    }
    /** `of`: the clock. `moves`: how far what moves is from the four sides, and that there is no such thing. */
    @Called static int put(byte[] png, int[] of, int[] moves, int[] places) {
        Context c = Main.app;
        if (!now.dark) places(now.of.all = made(R.layout.widget), places, false);
        RemoteViews v = now.of.all;
        v.setImageViewIcon(now.dark ? R.id.dark : R.id.light, icon(png));
        if (now.dark && moves[4] == 0) {
            int k = R.id.moves, l = R.id.strips;
            v.setViewVisibility(k, View.VISIBLE);
            v.setViewPadding(k, moves[0], moves[1], moves[2], moves[3]);
            // what a strip says is written into this one: so it may not be closed
            v.setPendingIntentTemplate(l, PendingIntent.getBroadcast(c, 1, new Intent(c, Home.class), PendingIntent.FLAG_UPDATE_CURRENT | (LISTS ? PendingIntent.FLAG_MUTABLE : 0)));
            if (LISTS) {
                RemoteViews.RemoteCollectionItems.Builder all = new RemoteViews.RemoteCollectionItems.Builder().setHasStableIds(true);
                long nth = 0;
                for (RemoteViews s : now.of.strips) all.addItem(nth++, s);
                v.setRemoteAdapter(l, all.build());
            } else v.setRemoteAdapter(l, new Intent(null, Uri.parse("carb:" + now.id + now.lies), c, Strips.class).putExtra(AT, now.id).putExtra(LIES, now.lies));
        }
        int at = of[3], down = of[4];
        // of a view that is there already only what is said here changes
        int k = now.dark ? R.id.dark_clock : R.id.light_clock;
        long clock = (at & 0xffffffffL) * 1000, time = System.currentTimeMillis();
        boolean ends = down != 0 && clock > time;
        v.setViewVisibility(k, at != 0 ? View.VISIBLE : View.GONE);
        if (at != 0) {
            v.setViewPadding(k, of[0], of[1], 0, 0);
            v.setTextViewTextSize(k, android.util.TypedValue.COMPLEX_UNIT_PX, of[2] * .84f);
            v.setTextColor(k, of[5]);
            v.setChronometerCountDown(k, down != 0);
            v.setChronometer(k, SystemClock.elapsedRealtime() + clock - time, null, ends || down == 0);
            if (down != 0 && !ends) v.setTextViewText(k, DateUtils.formatElapsedTime(0));
        }
        if (now.dark && !now.lies) stands = v;
        if (!now.last) return 0;
        for (RemoteViews r : new RemoteViews[] { stands, v }) r.setOnClickPendingIntent(android.R.id.background, PendingIntent.getActivity(c, 0, window(c, null), PendingIntent.FLAG_IMMUTABLE));
        AppWidgetManager.getInstance(c).updateAppWidget(now.id, v == stands ? v : new RemoteViews(v, stands));
        if (!LISTS) AppWidgetManager.getInstance(c).notifyAppWidgetViewDataChanged(now.id, R.id.strips);
        // the next picture: when the clock is at its end, and when the day is
        long day = LocalDate.now().plusDays(1).atStartOfDay(ZoneId.systemDefault()).toInstant().toEpochMilli();
        then.put(now.id, ends ? Math.min(day, clock) : day);
        // whichever of them is the first
        long first = Collections.min(then.values());
        AlarmManager a = c.getSystemService(AlarmManager.class);
        PendingIntent p = PendingIntent.getBroadcast(c, 0, new Intent("carb.wake", null, c, Home.class), PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
        if (first < day && (Build.VERSION.SDK_INT < 31 || a.canScheduleExactAlarms())) a.setExact(AlarmManager.RTC, first, p); else a.set(AlarmManager.RTC, first, p);
        return 0;
    }
    @Called static int offer() {
        AppWidgetManager m = AppWidgetManager.getInstance(Main.app);
        return m != null && m.isRequestPinAppWidgetSupported() && m.requestPinAppWidget(me(), null, null) ? 1 : 0;
    }
    /** The app looks at what is wanted, and paints it. */
    private static native int woke();
    private static native void tapped(int list, int row, int node);
}
