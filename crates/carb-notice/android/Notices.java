package carb.notice;
import android.Manifest;
import android.app.*;
import android.content.*;
import android.graphics.*;
import android.media.*;
import android.net.Uri;
import android.os.Build;
import android.os.SystemClock;
import android.os.UserManager;
import android.provider.Settings;
import android.view.View;
import android.widget.RemoteViews;
import java.io.*;
import java.time.*;
import java.util.*;
import java.util.concurrent.Executor;
import org.json.*;
import carb.rt.*;
/**
 * What is to be shown is on the disk until it was shown, and one alarm stands for the earliest of it. `run` looks at all
 * of it anew: after every change, when the alarm rings, after the phone was off, got another time or another version of the
 * app. So no order of these events can lose one, and none of it needs the app itself.
 * Until the person has entered the code after a reboot, the phone gives out only what lies open: there it is said when an
 * alarm is to ring, and nothing else. So it rings without its words, and gets them when the code is entered.
 */
public final class Notices extends BroadcastReceiver {
    private static final String OPENS = "carb.notice", RINGS = "carb.alarm";
    /** An alarm that nobody answers is quiet after so long, and still there. */
    private static final long PATIENCE = 600000;
    /** Until then it is said again and again: just after a reboot the system has no voice yet, it stops when the person looks at the
     * notices, and any other notice takes the voice from it. What sounds already goes on as it is. A phone that spares its battery
     * wakes nobody more than 72 times an hour. */
    private static final long AGAIN = 10000;
    @Override public void onReceive(Context c, Intent i) {
        if (i.hasExtra(RINGS)) done(c, i.getIntExtra(RINGS, 0));
        if (run(c)) c.sendBroadcast(new Intent("carb.wake").setPackage(c.getPackageName()));
        if (Main.on != null) is(may(c) ? 1 : 0);
    }

    @Called static int begin() {
        Main.parts.add(new Main.Part() {
            @Override public void front(boolean is) {
                if (!is) return;
                Intent i = Main.on.opened(OPENS);
                if (i != null) { int id = i.getIntExtra(OPENS, 0); opened(id); hide(id); }
                else disk.execute(() -> run(Main.app));
                is(may(Main.app) ? 1 : 0);
            }
        });
        return 0;
    }
    @Called static int show(int id, String title, String text, String end, String sign, int full, int ink, int lasts, int after, int day, int minute, int rings, byte[] png) {
        Context m = Main.app;
        JSONObject o = new JSONObject();
        try {
            o.put("title", title).put("text", text).put("end", end).put("sign", sign).put("full", full).put("ink", ink).put("lasts", lasts).put("rings", rings != 0);
            if (after >= 0) o.put("at", System.currentTimeMillis() + after * 1000L); else o.put("day", day).put("minute", minute);
        } catch (JSONException e) { throw new IllegalArgumentException(e); }
        if (!may(m) && Build.VERSION.SDK_INT >= 33 && Main.on != null) Leave.asks(Manifest.permission.POST_NOTIFICATIONS);
        disk.execute(() -> {
            File f = picture(m, String.valueOf(id));
            f.delete();
            if (png.length > 0) try (OutputStream out = new FileOutputStream(f)) { out.write(png); } catch (IOException e) { f.delete(); }
            bare(m).edit().remove(String.valueOf(id)).apply();
            kept(m).edit().putString(String.valueOf(id), o.toString()).apply();
            run(m);
        });
        return 0;
    }
    @Called static int hide(int id) {
        disk.execute(() -> { done(Main.app, id); run(Main.app); });
        return 0;
    }
    /** Nothing more of it is to come; not while `run` still writes down when it is to ring again. */
    private static synchronized void done(Context c, int id) {
        SharedPreferences.Editor e = kept(c).edit();
        // before the code is entered the words cannot be thrown away yet
        (locked(c) ? e.putBoolean(String.valueOf(id), false) : e.remove(String.valueOf(id))).apply();
        manager(c).cancel(id);
        manager(c).cancel(RINGS, id);
    }
    /** The place of the system where the person decides. */
    @Called static int ask() {
        Main.goes(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, Main.app.getPackageName()), -1);
        return 0;
    }
    /** What the person allows. */
    private static native void is(int may);
    /** This one was tapped. */
    private static native void opened(int id);
    private static final Executor disk = Away.turn();

    private static boolean locked(Context c) { return !c.getSystemService(UserManager.class).isUserUnlocked(); }
    private static SharedPreferences kept(Context c) { return locked(c) ? bare(c) : c.getSharedPreferences("notices", 0); }
    /** What lies open: when an alarm is to ring, or `false` for one that was answered before its words could be read. */
    private static SharedPreferences bare(Context c) { return c.createDeviceProtectedStorageContext().getSharedPreferences("alarms", 0); }
    private static File picture(Context c, String id) { return new File(c.getNoBackupFilesDir(), "notice-" + id); }
    private static NotificationManager manager(Context c) { return c.getSystemService(NotificationManager.class); }
    private static boolean may(Context c) { return manager(c).areNotificationsEnabled(); }
    private static boolean exact(Context c) { return Build.VERSION.SDK_INT < 31 || c.getSystemService(AlarmManager.class).canScheduleExactAlarms(); }

    /** Something was shown. On the thread of the window when the system calls, and on the one for the disk. */
    private static synchronized boolean run(Context c) {
        boolean shown = false, loud = false, locked = locked(c);
        SharedPreferences bare = bare(c), kept = kept(c);
        Map<String, ?> all = kept.getAll(), said = bare.getAll();
        SharedPreferences.Editor e = kept.edit(), open = bare.edit().clear();
        long now = System.currentTimeMillis(), next = Long.MAX_VALUE;
        for (String k : all.keySet()) try {
            if (said.get(k) instanceof Boolean) { if (!locked) e.remove(k); continue; }
            JSONObject o = new JSONObject(String.valueOf(all.get(k)));
            long lasts = o.optInt("lasts") * 1000L, at = o.optLong("at");
            if (at == 0) at = LocalDate.ofEpochDay(o.getInt("day")).atStartOfDay().plusMinutes(o.getInt("minute")).atZone(ZoneId.systemDefault()).toInstant().toEpochMilli();
            String end = o.optString("end");
            if (lasts > 0 && at + lasts <= now) {
                if (end.isEmpty()) { e.remove(k); continue; }
                // what comes instead of it, even if the phone was off while it counted
                o.put("text", end).put("lasts", 0).put("at", at += lasts).remove("again");
                lasts = 0;
            }
            boolean alarm = o.optBoolean("rings") && (lasts == 0 || !end.isEmpty()), rings = alarm && lasts == 0 && at + PATIENCE > now;
            long then = at > now ? at : o.optLong("again");
            if (then <= now) {
                // it waits for the word of the person, but it does not come a day late
                if (!may(c)) { if (at + 86400000 < now) e.remove(k); continue; }
                shown |= !o.has("again");
                post(c, Integer.parseInt(k), o, lasts > 0 ? at + lasts : 0, rings);
                if (!rings && (lasts == 0 || end.isEmpty())) { e.remove(k); continue; }
                then = rings ? now + AGAIN : at + lasts;
                e.putString(k, o.put("again", then).toString());
            }
            if (alarm) {
                JSONObject is = new JSONObject(o, new String[] { "at", "day", "minute", "rings" });
                if (lasts > 0) is.put("at", at + lasts);
                open.putString(k, is.toString());
            }
            if (then < next) { next = then; loud = alarm && (at > now ? lasts == 0 : !rings); }
        } catch (JSONException x) { e.remove(k); }
        // on the disk before the system is asked to wake us: `apply` would be a tenth of a second late, and a process ends when it likes
        e.commit();
        if (!locked) {
            open.commit();
            // a picture is there as long as its notice is to come
            String[] pictures = c.getNoBackupFilesDir().list((d, s) -> s.startsWith("notice-") && !kept.contains(s.substring(7)));
            if (pictures != null) for (String s : pictures) picture(c, s.substring(7)).delete();
        }
        AlarmManager a = c.getSystemService(AlarmManager.class);
        PendingIntent p = again(c);
        if (next == Long.MAX_VALUE) a.cancel(p);
        // the system shows that there is an alarm, and wakes up for it whatever it spares
        else if (loud && exact(c)) a.setAlarmClock(new AlarmManager.AlarmClockInfo(next, opens(c, null)), p);
        else if (exact(c)) a.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, next, p);
        else a.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, next, p);
        return shown;
    }
    private static PendingIntent again(Context c) { return PendingIntent.getBroadcast(c, 0, new Intent(c, Notices.class), PendingIntent.FLAG_IMMUTABLE); }
    /** The app, and the word that this one was tapped (`null`: none). */
    private static PendingIntent opens(Context c, Integer id) {
        Intent i = id == null ? new Intent(c, Main.class) : Main.own(c, OPENS).putExtra(OPENS, id);
        return PendingIntent.getActivity(c, id == null ? 0 : id, i, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
    }
    private static void post(Context c, int id, JSONObject o, long until, boolean rings) {
        CharSequence us = c.getApplicationInfo().loadLabel(c.getPackageManager());
        String title = o.optString("title", "\u23F0 " + us), text = o.optString("text"), sign = o.optString("sign");
        // a channel keeps the sound it was made with, so there is one for each of the two
        boolean own = rings && !chosen(c);
        String to = own ? RINGS + ".own" : rings ? RINGS : OPENS;
        NotificationChannel n = new NotificationChannel(to, rings ? "\u23F0 " + us : us, NotificationManager.IMPORTANCE_HIGH);
        if (rings) {
            manager(c).deleteNotificationChannel(own ? RINGS : RINGS + ".own");
            n.setSound(own ? Uri.parse("android.resource://" + c.getPackageName() + "/raw/alarm") : Settings.System.DEFAULT_ALARM_ALERT_URI, new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_ALARM).build());
            n.setVibrationPattern(new long[] { 0, 500, 500 });
        }
        manager(c).createNotificationChannel(n);
        // Android 16 makes a heap of all that has no group, and only the first of it sounds: each has a group of its own. The
        // heap comes even so, later and in silence, but not for a group with a head: an alarm stands alone, its button in sight
        Notification.Builder b = new Notification.Builder(c, to).setGroup(to + id).setContentTitle(title).setContentText(text).setAutoCancel(true).setOnlyAlertOnce(!rings && !sign.isEmpty())
            .setSmallIcon(R.drawable.sign).setColor(c.getColor(R.color.sign))
            .setContentIntent(opens(c, id))
            .setStyle(new Notification.BigTextStyle().bigText(text));
        // the system ends a notice on time and says so, whether or not the app may have exact alarms
        if (until > 0) b.setTimeoutAfter(Math.max(1, until - System.currentTimeMillis())).setDeleteIntent(again(c));
        Bitmap p = BitmapFactory.decodeFile(picture(c, String.valueOf(id)).getPath());
        if (until > 0 || !sign.isEmpty()) b.setStyle(new Notification.DecoratedCustomViewStyle())
            .setCustomContentView(ring(c, o, text, until, 1, null)).setCustomBigContentView(ring(c, o, text, until, 9, p));
        else if (p != null) b.setLargeIcon(p).setStyle(new Notification.BigPictureStyle().bigPicture(p).bigLargeIcon((Bitmap) null).setSummaryText(text));
        if (rings) {
            PendingIntent quiet = PendingIntent.getBroadcast(c, id, new Intent(RINGS, null, c, Notices.class).putExtra(RINGS, id), PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
            b.setCategory(Notification.CATEGORY_ALARM).setDeleteIntent(quiet).addAction(new Notification.Action.Builder(null, c.getText(android.R.string.ok), quiet).build());
        }
        Notification is = b.build();
        // its sound goes on and on
        if (rings) is.flags |= Notification.FLAG_INSISTENT;
        if (rings) manager(c).notify(RINGS, id, new Notification.Builder(c, to).setGroup(to + id).setGroupSummary(true).setGroupAlertBehavior(Notification.GROUP_ALERT_CHILDREN).setSmallIcon(R.drawable.sign).build());
        manager(c).notify(id, is);
        if (!rings) manager(c).cancel(RINGS, id);
    }
    /** The person has a sound for alarms, and it can be played. Without one the system would ring in silence. */
    private static boolean chosen(Context c) {
        try { RingtoneManager.openDefaultRingtoneUri(c, Settings.System.DEFAULT_ALARM_ALERT_URI).close(); return true; } catch (IOException | RuntimeException e) { return false; }
    }
    private static RemoteViews ring(Context c, JSONObject o, String text, long until, int lines, Bitmap p) {
        RemoteViews v = new RemoteViews(c.getPackageName(), R.layout.ring);
        v.setTextViewText(R.id.title, o.optString("title"));
        v.setTextViewText(R.id.text, text);
        v.setInt(R.id.text, "setMaxLines", lines);
        v.setInt(R.id.ring, "setColorFilter", o.optInt("ink"));
        v.setInt(R.id.ring, "setImageLevel", o.optInt("full", 100) * 100);
        if (until > 0) { v.setChronometerCountDown(R.id.sign, true); v.setChronometer(R.id.sign, SystemClock.elapsedRealtime() + until - System.currentTimeMillis(), null, true); }
        else v.setTextViewText(R.id.sign, o.optString("sign"));
        if (p != null) { v.setImageViewBitmap(R.id.picture, p); v.setViewVisibility(R.id.picture, View.VISIBLE); }
        return v;
    }
}
