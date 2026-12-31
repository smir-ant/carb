package carb.play;
import android.content.*;
import android.media.*;
import android.media.session.*;
import android.os.*;
import carb.rt.*;
/**
 * One file that plays, and how the phone, headphones and a watch steer it. All of it happens on the thread of the window; only the
 * bytes are asked for on another one.
 */
final class Play extends MediaDataSource {
    static Play now;
    @Called static int put(int turn, int size, String name) { if (now != null) now.p.release(); new Play(turn, size, name); return 0; }
    @Called static int go(int on) { if (now != null) { now.goes(on != 0); if (back) { back = false; now.tells(); } } return 0; }
    @Called static int to(int ms) { if (now != null && now.is > 1) { now.over = false; now.p.seekTo(ms, MediaPlayer.SEEK_CLOSEST); now.tells(); } return 0; }
    @Called static int look() { if (now != null) is(now.is, now.at(), now.is_long()); return 0; }

    private static final AudioAttributes HOW = new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build();
    private static final AudioManager m = Main.app.getSystemService(AudioManager.class);
    /** Another app wants to be heard: for good, or for a moment, as a call does, and then it goes on by itself. */
    static boolean back;
    private static final AudioFocusRequest ear = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN).setAudioAttributes(HOW).setOnAudioFocusChangeListener(n -> {
        if (now == null || n == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK) return;
        if (n == AudioManager.AUDIOFOCUS_GAIN) { if (back) go(1); return; }
        back = now.wants && n == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT;
        if (now.wants) now.goes(false); else now.tells();
    }).build();
    /** By this the locked screen, the headphones and a watch know what plays, and steer it. */
    static final MediaSession session = new MediaSession(Main.app, "play");
    static {
        session.setCallback(new MediaSession.Callback() {
            @Override public void onPlay() { go(1); }
            @Override public void onPause() { go(0); }
            @Override public void onStop() { go(0); }
            @Override public void onSeekTo(long ms) { to((int) ms); }
        });
    }

    final String name;
    private final int turn, size;
    private final MediaPlayer p = new MediaPlayer();
    /** As `Said`; and whether it is to go on as soon as it can. */
    int is = 1;
    boolean wants;
    /** At its end the system says that it is somewhere else. */
    private boolean over;
    private Play(int turn, int size, String name) {
        now = this;
        this.turn = turn;
        this.size = size;
        this.name = name;
        back = false;
        p.setAudioAttributes(HOW);
        // the phone sleeps, and it goes on
        p.setWakeMode(Main.app, PowerManager.PARTIAL_WAKE_LOCK);
        p.setOnPreparedListener(x -> { if (now != this) return; is = 3; if (wants) goes(true); else tells(); });
        p.setOnCompletionListener(x -> { if (now == this && is == 2) { wants = false; over = true; is = 3; tells(); m.abandonAudioFocusRequest(ear); } });
        p.setOnErrorListener((x, what, more) -> { if (now == this) { wants = false; is = 4; tells(); } return true; });
        p.setOnSeekCompleteListener(x -> { if (now == this) tells(); });
        p.setOnVideoSizeChangedListener((x, w, h) -> { if (now != this || w == 0) return; wide = w; high = h; fits(); sees(w, h); });
        p.setDataSource(this);
        p.prepareAsync();
        tells();
    }
    void goes(boolean on) {
        wants = on;
        if (is < 2 || is > 3 || on == (is == 2)) return;
        if (on && !Main.isFront() && p.getVideoWidth() == 0 && !Stays.stands()) return;
        if (on && m.requestAudioFocus(ear) != AudioManager.AUDIOFOCUS_REQUEST_GRANTED) { wants = false; return; }
        over = false;
        if (on) p.start(); else p.pause();
        is = on ? 2 : 3;
        tells();
    }
    int at() { return over ? is_long() : is == 2 || is == 3 ? p.getCurrentPosition() : 0; }
    private int is_long() { return is == 2 || is == 3 ? p.getDuration() : 0; }
    /** The headphones are pulled out: what was in the ear is not for the room. */
    private static final BroadcastReceiver pulled = new BroadcastReceiver() { @Override public void onReceive(Context c, Intent i) { go(0); } };
    private static boolean loud;
    /** To everybody who wants to know. */
    private void tells() {
        if (loud != (loud = is == 2)) { if (loud) Main.app.registerReceiver(pulled, new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY)); else Main.app.unregisterReceiver(pulled); }
        session.setMetadata(new MediaMetadata.Builder().putString(MediaMetadata.METADATA_KEY_TITLE, name).putLong(MediaMetadata.METADATA_KEY_DURATION, is_long()).build());
        session.setPlaybackState(new PlaybackState.Builder().setState(is == 2 ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED, at(), is == 2 ? 1 : 0)
            .setActions(PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PAUSE | PlaybackState.ACTION_PLAY_PAUSE | PlaybackState.ACTION_STOP | PlaybackState.ACTION_SEEK_TO).build());
        session.setActive(is == 2 || is == 3);
        // whoever sees a film has it before them, and it rests when they go
        if (p.getVideoWidth() > 0) Stays.ends(); else Stays.is();
        look();
    }

    // ---- a film --------------------------------------------------------------------------------------------------------------
    private int wide, high;
    private static boolean eye;
    private static final Under under = new Under((s, w, h) -> { if (now != null && now.is != 4) now.p.setSurface(s); });
    private void fits() { if (eye && wide > 0) under.fits(wide, high); }
    @Called static int eye(int on) { eye = on != 0; if (!eye) under.clear(); else if (now != null) now.fits(); return 0; }
    @Called static int at(int x, int y, int w, int h) { under.at(x, y, w, h); return 0; }

    // ---- on a thread of the player ---------------------------------------------------------------------------------------------
    @Override public int readAt(long at, byte[] to, int from, int n) {
        byte[] b = bytes(turn, (int) at, Math.min(n, 1 << 16));
        if (b.length == 0) return -1;
        System.arraycopy(b, 0, to, from, b.length);
        return b.length;
    }
    @Override public long getSize() { return size; }
    @Override public void close() {}
    private static native byte[] bytes(int turn, int at, int n);
    private static native void is(int said, int at, int is_long);
    private static native void sees(int w, int h);
}
