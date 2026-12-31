package carb.bright;
import android.view.*;
import carb.rt.*;
/** A word to the window: the screen is so while that window is in front, and asks nobody for it. Below 0 it is as the person has it. */
final class Bright {
    private Bright() {}
    @Called static int work(int much) {
        if (Main.on == null) return 0;
        Window w = Main.on.getWindow();
        WindowManager.LayoutParams a = w.getAttributes();
        a.screenBrightness = much < 0 ? WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_NONE : much / 100f;
        w.setAttributes(a);
        return 1;
    }
}
