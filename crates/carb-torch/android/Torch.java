package carb.torch;
import android.hardware.camera2.*;
import android.os.*;
import carb.rt.*;
/** The first camera with a light. Another app, or the person, may switch it too: the system tells how it is. */
final class Torch extends CameraManager.TorchCallback {
    private static CameraManager m;
    private static String id;
    @Called static int look() {
        m = Main.app.getSystemService(CameraManager.class);
        new Thread(() -> {
            try {
                for (String c : m.getCameraIdList()) if (id == null && Boolean.TRUE.equals(m.getCameraCharacteristics(c).get(CameraCharacteristics.FLASH_INFO_AVAILABLE))) id = c;
            } catch (CameraAccessException | IllegalArgumentException e) { return; }
            if (id != null) m.registerTorchCallback(new Torch(), new Handler(Looper.getMainLooper()));
        }).start();
        return 0;
    }
    /** While the camera is in use there is no light, and the callback has said so. */
    @Called static int set(int on) {
        try { if (id != null) m.setTorchMode(id, on != 0); } catch (CameraAccessException | IllegalArgumentException e) { return 0; }
        return 1;
    }
    @Override public void onTorchModeChanged(String c, boolean on) { if (c.equals(id)) is(on ? 1 : 0); }
    @Override public void onTorchModeUnavailable(String c) { if (c.equals(id)) is(-1); }
    private static native void is(int on);
}
