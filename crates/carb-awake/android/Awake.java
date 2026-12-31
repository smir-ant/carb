package carb.awake;
import android.view.WindowManager;
import carb.rt.*;
/** A word to the window: Android keeps the screen lit as long as that window is in front, and asks nobody for it. */
final class Awake {
    private Awake() {}
    @Called static int work(int on) {
        if (Main.on == null) return 0;
        Main.on.getWindow().setFlags(on != 0 ? WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON : 0, WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        return on;
    }
}
