package carb.place;
import android.Manifest;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.location.*;
import android.os.*;
import android.provider.Settings;
import carb.rt.*;
/**
 * Everything in this phone that knows the place, without the services of Google: satellites, networks, and what the system
 * makes of both. They speak in turn; Rust keeps the best. An answer "only roughly" is as good as the other: then all of them
 * are rough.
 */
final class Place implements LocationListener {
    private static final String FINE = Manifest.permission.ACCESS_FINE_LOCATION, ROUGH = Manifest.permission.ACCESS_COARSE_LOCATION;
    /** Where it was so long ago is a first answer. */
    private static final long FRESH = 600;
    private static final LocationManager m = Main.app.getSystemService(LocationManager.class);
    private static final Place me = new Place();
    private Place() {}
    /** `BUSY`: it is switched off. */
    @Called static int state() {
        if (!Main.app.getPackageManager().hasSystemFeature(PackageManager.FEATURE_LOCATION)) return Leave.CANNOT;
        int is = Leave.is(ROUGH);
        return is == Leave.YES && !m.isLocationEnabled() ? Leave.BUSY : is;
    }
    @Called static int ask() {
        int is = state();
        if (is == Leave.BUSY) Main.goes(new Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS), -1);
        return is > Leave.NO ? is : Leave.ask(ROUGH, FINE);
    }
    @Called static int work(int on) {
        m.removeUpdates(me);
        if (on != 0) for (String by : m.getAllProviders()) if (!by.equals(LocationManager.PASSIVE_PROVIDER)) try {
            m.requestLocationUpdates(by, 1000, 0, me, Looper.getMainLooper());
            Location last = m.getLastKnownLocation(by);
            if (last != null && age(last) < FRESH) me.onLocationChanged(last);
        } catch (SecurityException | IllegalArgumentException e) { /* Android 11 has satellites only for who may know exactly; or it has just gone */ }
        return 1;
    }
    /** Seconds, by the clock that nobody sets. */
    private static long age(Location l) { return (SystemClock.elapsedRealtimeNanos() - l.getElapsedRealtimeNanos()) / 1000000000; }
    @Override public void onLocationChanged(Location l) {
        if (l.hasAccuracy()) found((int) Math.round(l.getLatitude() * 1e7), (int) Math.round(l.getLongitude() * 1e7), l.getAccuracy(), (int) (System.currentTimeMillis() / 1000 - age(l)));
    }
    @Override public void onProviderEnabled(String by) {}
    @Override public void onProviderDisabled(String by) {}
    private static native void found(int lat, int lon, float near, int when);
}
