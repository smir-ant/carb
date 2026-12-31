package carb.buzz;
import android.content.Context;
import android.media.AudioAttributes;
import android.os.*;
import android.provider.Settings;
import carb.rt.*;
final class Buzz {
    private Buzz() {}
    private static Vibrator v;
    private static Vibrator v() {
        if (v == null) v = Build.VERSION.SDK_INT < 31 ? (Vibrator) Main.app.getSystemService(Context.VIBRATOR_SERVICE) : Main.app.getSystemService(VibratorManager.class).getDefaultVibrator();
        return v;
    }
    /** 0: there is none; 1: it stands still to spare the battery; 2: the person wants no answer under a finger; 3: all of it. */
    @Called static int can() {
        if (!v().hasVibrator()) return 0;
        if (Build.VERSION.SDK_INT < 35 && Main.app.getSystemService(PowerManager.class).isPowerSaveMode()) return 1;
        return Settings.System.getInt(Main.app.getContentResolver(), Settings.System.HAPTIC_FEEDBACK_ENABLED, 1) == 0 ? 2 : 3;
    }
    /** What the maker has tuned for this motor; where there is none, Android has something like it. */
    @Called static int tick() { v().vibrate(VibrationEffect.createPredefined(VibrationEffect.EFFECT_TICK)); return 0; }
    /** Android begins with a rest. */
    @Called static int play(int[] onOff) {
        long[] all = new long[onOff.length + 1];
        for (int i = 0; i < onOff.length; i++) all[i + 1] = onOff[i];
        // Unsaid, a short one is an answer to a touch, and before 13 so is one of USAGE_MEDIA
        v().vibrate(VibrationEffect.createWaveform(all, -1), new AudioAttributes.Builder().setUsage(Build.VERSION.SDK_INT < 33 ? AudioAttributes.USAGE_NOTIFICATION : AudioAttributes.USAGE_MEDIA).build());
        return 0;
    }
    @Called static int stop() { v().cancel(); return 0; }
}
