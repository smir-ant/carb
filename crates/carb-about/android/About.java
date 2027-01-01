package carb.about;
import android.app.ActivityManager;
import android.content.*;
import android.content.res.Resources;
import android.net.*;
import android.os.*;
import carb.rt.*;
/** What this phone says of itself. Its name, its numbers and who uses it are not asked for. */
final class About {
    private About() {}
    @Called static int machine() {
        ActivityManager.MemoryInfo m = new ActivityManager.MemoryInfo();
        Main.app.getSystemService(ActivityManager.class).getMemoryInfo(m);
        known(Build.MANUFACTURER, Build.MODEL, Build.VERSION.RELEASE, Runtime.getRuntime().availableProcessors(), m.totalMem);
        return 0;
    }
    /** That of the system, and not the one Android has picked for us. */
    @Called static int language() { speaks(Resources.getSystem().getConfiguration().getLocales().get(0).toLanguageTag()); return 0; }

    /** Of a hundred, and in the last bit whether it is fed; -1: there is none. */
    @Called static int battery() {
        Intent i = Main.app.registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        if (i == null || !i.getBooleanExtra(BatteryManager.EXTRA_PRESENT, true)) return -1;
        int full = i.getIntExtra(BatteryManager.EXTRA_LEVEL, -1), of = i.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
        return full < 0 || of <= 0 ? -1 : full * 100 / of << 1 | (i.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) != 0 ? 1 : 0);
    }
    /** 0 there is none, 1 nobody counts, 2 the person pays by the amount, 3 there is one. */
    @Called static int net() {
        ConnectivityManager m = Main.app.getSystemService(ConnectivityManager.class);
        NetworkCapabilities n;
        // Android 11 takes some apps for others here, by a mistake of its own
        try { n = m.getNetworkCapabilities(m.getActiveNetwork()); } catch (SecurityException e) { return 3; }
        if (n == null || !n.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)) return 0;
        return n.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED) || n.hasCapability(NetworkCapabilities.NET_CAPABILITY_TEMPORARILY_NOT_METERED) ? 1 : 2;
    }
    /** In MiB. */
    @Called static int room() { return (int) (Main.app.getFilesDir().getUsableSpace() >> 20); }
    private static native void known(String maker, String model, String version, int cores, long memory);
    private static native void speaks(String language);
}
