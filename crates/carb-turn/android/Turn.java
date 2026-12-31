package carb.turn;
import android.content.pm.ActivityInfo;
import carb.rt.*;
/** A word to the window; one that is made anew hears it again. */
final class Turn implements Main.Part {
    private static final int[] WAYS = {ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT, ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE, ActivityInfo.SCREEN_ORIENTATION_LOCKED, ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED};
    private static int is = 3;
    private static Turn hears;
    @Called static int work(int way) {
        is = way;
        if (hears == null) Main.parts.add(hears = new Turn());
        if (Main.on == null) return 0;
        Main.on.setRequestedOrientation(WAYS[way]);
        return way < 3 ? 1 : 0;
    }
    @Override public void front(boolean in) { if (in) work(is); }
}
