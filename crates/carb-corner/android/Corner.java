package carb.corner;
import android.app.*;
import android.content.*;
import android.content.pm.PackageManager;
import android.util.Rational;
import carb.rt.*;
/** A picture in a picture, as the system calls it. Phones with little memory have none. */
final class Corner {
    private Corner() {}
    @Called static int is() {
        if (Main.on == null) return 0;
        return !Main.app.getPackageManager().hasSystemFeature(PackageManager.FEATURE_PICTURE_IN_PICTURE) ? -1 : Main.on.isInPictureInPictureMode() ? 1 : 0;
    }
    @Called static int set(int wide, int high) {
        if (is() < 0 || Main.on == null) return 0;
        // the window that is there comes to the front, and with that it is large
        if (wide == 0) return Main.goes(new Intent(Main.on, Main.on.getClass()), -1) ? 1 : 0;
        // the system knows no shape narrower or lower than that
        int w = Math.max(wide, high * 100 / 239 + 1), h = Math.max(high, wide * 100 / 239 + 1);
        return Main.on.enterPictureInPictureMode(new PictureInPictureParams.Builder().setAspectRatio(new Rational(w, h)).build()) ? 1 : 0;
    }
}
