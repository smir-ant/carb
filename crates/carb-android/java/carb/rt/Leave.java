package carb.rt;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.provider.Settings;
import java.util.*;
/** The question of the system whether the app may have something. */
public final class Leave {
    private Leave() {}
    public static final int NOTHING = 0, ASKED = 1, YES = 2, NO = 3, CANNOT = 4, BUSY = 5;
    /** What the person was asked for since the app has begun. */
    private static final Set<String> asked = new HashSet<>();
    public static int is(String what) { return Main.app.checkSelfPermission(what) == PackageManager.PERMISSION_GRANTED ? YES : asked.contains(what) || again(what) ? NO : NOTHING; }
    /** The person has refused, and may be asked once more. */
    private static boolean again(String what) { return Main.on != null && Main.on.shouldShowRequestPermissionRationale(what); }
    /** For all of these together, though the first is what counts. */
    public static int ask(String... what) {
        int is = is(what[0]);
        if (is == YES || Main.on == null) return is;
        // who has refused for good is not asked, nothing at all would happen: so there is the page where it is decided
        if (!asked.add(what[0]) && !again(what[0])) { Main.goes(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", Main.app.getPackageName(), null)), -1); return is; }
        asks(what);
        return ASKED;
    }
    /** The system has one question at a time, and throws another away: it waits here until the window is in front again. */
    private static final ArrayDeque<String[]> waits = new ArrayDeque<>();
    static { Main.parts.add(new Main.Part() { @Override public void front(boolean is) { if (is && waits.poll() != null) next(); } }); }
    private static void next() { if (!waits.isEmpty()) Main.on.requestPermissions(waits.peek(), 0); }
    public static void asks(String... what) { waits.add(what); if (waits.size() == 1) next(); }
}
