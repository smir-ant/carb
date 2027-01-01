package carb.play;
import android.app.*;
import android.content.*;
import android.content.pm.ServiceInfo;
import android.graphics.drawable.Icon;
import android.os.IBinder;
import carb.rt.*;
/** While music goes on the system lets the app live, and shows the person what plays. */
public final class Stays extends Service {
    private static final int ID = 0x506c6179;
    private static Stays on;
    static void is() {
        if (on != null) on.shows();
        else if (Play.now.is == 2) try { Main.app.startForegroundService(new Intent(Main.app, Stays.class)); } catch (IllegalStateException e) { /* begun from afar: it plays as long as the app lives */ }
    }
    /** Nothing that anybody could hear from afar. */
    static void ends() {
        if (on == null) return;
        on.stopForeground(STOP_FOREGROUND_REMOVE);
        on.getSystemService(NotificationManager.class).cancel(ID);
        on.stopSelf();
        on = null;
    }
    /** From afar nobody gets the ear of the person but who stands in their sight: first that, then the sound. False: it is on its way there, and
     *  lets go on what is to. */
    static boolean stands() {
        try {
            if (on != null) on.startForeground(ID, on.notice(true), ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
            else Main.app.startForegroundService(new Intent(Main.app, Stays.class).setAction(GOES));
        } catch (IllegalStateException e) { return true; }
        return on != null;
    }
    private static final String TURNS = "turns", GOES = "goes";
    @Override public void onCreate() {
        on = this;
        getSystemService(NotificationManager.class).createNotificationChannel(new NotificationChannel("carb.play", getApplicationInfo().loadLabel(getPackageManager()), NotificationManager.IMPORTANCE_LOW));
    }
    /** An action: the button of the notice was pressed. */
    @Override public int onStartCommand(Intent i, int flags, int id) {
        // the notice of an app that the system has ended: its button starts it anew, and there is nothing to go on with
        Away.start(this);
        // that is what the system wants of whoever was begun so, whatever comes then
        startForeground(ID, notice(true), ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
        if (Play.now == null) { stopForeground(STOP_FOREGROUND_REMOVE); stopSelf(); return START_NOT_STICKY; }
        if (i != null && i.getAction() != null) Play.go(GOES.equals(i.getAction()) || !Play.now.wants ? 1 : 0);
        shows();
        return START_NOT_STICKY;
    }
    private void shows() {
        boolean plays = Play.now.is == 2;
        // whoever gives this away for the time of a call does not get it back after it
        if (plays || Play.back) try { startForeground(ID, notice(plays), ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK); return; } catch (IllegalStateException e) { /* as above */ }
        // it stays there to go on by, and can be swiped away
        stopForeground(STOP_FOREGROUND_DETACH);
        getSystemService(NotificationManager.class).notify(ID, notice(plays));
    }
    private Notification notice(boolean plays) {
        PendingIntent app = PendingIntent.getActivity(this, 0, getPackageManager().getLaunchIntentForPackage(getPackageName()), PendingIntent.FLAG_IMMUTABLE);
        PendingIntent turns = PendingIntent.getForegroundService(this, 0, new Intent(this, Stays.class).setAction(TURNS), PendingIntent.FLAG_IMMUTABLE);
        int sign = plays ? android.R.drawable.ic_media_pause : android.R.drawable.ic_media_play;
        return new Notification.Builder(this, "carb.play").setSmallIcon(android.R.drawable.ic_media_play).setContentTitle(Play.now == null ? "" : Play.now.name).setContentIntent(app)
            .setVisibility(Notification.VISIBILITY_PUBLIC).setStyle(new Notification.MediaStyle().setMediaSession(Play.session.getSessionToken()).setShowActionsInCompactView(0))
            .addAction(new Notification.Action.Builder(Icon.createWithResource("android", sign), plays ? "Pause" : "Play", turns).build()).build();
    }
    /** The app was swiped away: what rests goes with it. */
    @Override public void onTaskRemoved(Intent i) { if (Play.now == null || Play.now.is != 2) { getSystemService(NotificationManager.class).cancel(ID); stopSelf(); } }
    @Override public void onDestroy() { if (on == this) on = null; }
    @Override public IBinder onBind(Intent i) { return null; }
}
