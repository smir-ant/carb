package my.zone;
import carb.rt.Called;
import java.util.TimeZone;
/** The half in Java. `Main.app` of `carb.rt` is the context of the app, `Main.on` its window while there is one. An
 *  `AndroidManifest.xml` beside this file adds what the part needs: a permission, a service. */
final class Zone {
    @Called static int ask() { is(TimeZone.getDefault().getID()); return 0; }
    private static native void is(String name);
}
