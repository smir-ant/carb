package carb.camera;
import android.Manifest;
import android.content.pm.PackageManager;
import android.graphics.ImageFormat;
import android.hardware.camera2.*;
import android.hardware.camera2.params.StreamConfigurationMap;
import android.media.*;
import android.os.*;
import android.util.Size;
import android.view.*;
import carb.rt.*;
import java.nio.ByteBuffer;
import java.util.*;
/**
 * The cameras of this phone. What they see goes from the camera to the screen without us: into a place under the window, which has
 * a hole there. So it goes on evenly whatever the app does, and costs it nothing.
 *
 * All that a camera says and is told happens on one thread of its own, `t`: opening takes a third of a second, and what was asked
 * for meanwhile is looked at when it is over (`settle`). There is never more than one open.
 */
final class Camera implements Main.Part {
    private static final String MAY = Manifest.permission.CAMERA;
    /** So many points are enough to read a code. */
    private static final long POINTS = 1280 * 960;
    private static final Camera me = new Camera();
    private final Handler h = new Handler(Looper.getMainLooper());
    private final CameraManager m = Main.app.getSystemService(CameraManager.class);
    /** The first one of each side: back, front. */
    private final String[] ids = new String[2];
    private Handler t;
    /** The side that is wanted, -1 none; and whether its light is to be on. */
    private volatile int wants = -1;
    private volatile boolean light;
    /** Somebody looks for something in the pictures. */
    private volatile boolean reads;
    private Camera() { Main.parts.add(this); }

    /** As `Leave`, and 4 this machine has none. */
    @Called static int state() { return Main.app.getPackageManager().hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY) ? Leave.is(MAY) : Leave.CANNOT; }
    @Called static int ask() { return state() == Leave.CANNOT ? Leave.CANNOT : Leave.ask(MAY); }
    /**
     * The other side is wanted, none (-1), or the same once more: another app may have had it. Under a question of the system
     * the last picture stays, and goes when the window comes back and nobody looks any more.
     */
    @Called static int work(int side, int reads) {
        me.wants = side;
        me.light = false;
        me.reads = reads != 0;
        if (side < 0 && Main.isFront()) me.under.clear();
        if (me.t == null) me.t = thread("camera", android.os.Process.THREAD_PRIORITY_DEFAULT);
        me.t.post(me::settle);
        return 1;
    }
    @Override public void front(boolean is) { if (is) h.post(() -> { if (wants < 0) under.clear(); }); }
    private static Handler thread(String name, int first) { HandlerThread t = new HandlerThread(name, first); t.start(); return new Handler(t.getLooper()); }
    @Called static int light(int on) { me.light = on != 0; if (me.t != null) me.t.post(me::looks); return 1; }
    @Called static int snap() { if (me.t != null) me.t.post(me::shoots); return 1; }

    // ---- the place under the window ------------------------------------------------------------------------------------------
    private final Under under = new Under((s, w, high) -> t.post(() -> {
        place = s;
        if (s != null) size = new Size(w, high);
        if (this.open == null) return;
        if (s != null) this.open.begins(); else this.open.device.close();
    }));
    /** Pictures of this size are to come into it. */
    private void fits(Size s) { if (wants >= 0) under.fits(s.getWidth(), s.getHeight()); }
    @Called static int at(int x, int y, int w, int h) { if (me.under.at(x, y, w, h)) me.t.post(me::stands); return 0; }

    // ---- from here on all is on the thread of the camera -------------------------------------------------------------------
    /** Where the pictures go, once it is there, and what fits into it. */
    private Surface place;
    private Size size;
    private Handler reader;
    private void stands() { if (open != null) open.stands(); }
    /** Between asking for a camera, or giving it back, and the answer. */
    private boolean busy;
    private Open open;
    /** What there is becomes what is wanted. */
    private void settle() {
        if (busy) return;
        int side = wants;
        if (side < 0) photo = false;
        if (open != null) { if (open.side != side) { busy = true; open.device.close(); } return; }
        if (side < 0) return;
        try {
            if (ids[0] == null && ids[1] == null) for (String id : m.getCameraIdList()) {
                Integer to = m.getCameraCharacteristics(id).get(CameraCharacteristics.LENS_FACING);
                int i = to != null && to == CameraMetadata.LENS_FACING_FRONT ? 1 : 0;
                if (ids[i] == null) ids[i] = id;
            }
            String id = ids[side] != null ? ids[side] : ids[1 - side];
            if (id == null) { say(4); return; }
            Open o = new Open(id, side);
            busy = true;
            m.openCamera(id, o, t);
        } catch (CameraAccessException | SecurityException | IllegalArgumentException e) { fails(e); }
    }
    /** Another app has it, or the system has taken it from all; `settle` comes back to it. */
    private void fails(Exception e) {
        busy = false;
        boolean off = e instanceof SecurityException || e instanceof CameraAccessException && ((CameraAccessException) e).getReason() == CameraAccessException.CAMERA_DISABLED;
        say(off ? 3 : 5);
    }
    private void say(int n) { h.post(() -> { if (wants >= 0) is(n); }); }
    /** The pictures go on, with the light as it is wanted. */
    private void looks() { if (open != null) open.looks(); }
    /** A photo is wanted from a camera that still begins: it takes it as soon as it can. */
    private boolean photo;
    private void shoots() { photo = open == null || !open.shoots(); }

    /** One camera, from the question for it to its end. */
    private final class Open extends CameraDevice.StateCallback {
        final int side;
        private final int stands;
        private final Size live;
        /** It looks at the person. */
        private final boolean mirror;
        private final ImageReader eye, film;
        CameraDevice device;
        private CameraCaptureSession session;
        Open(String id, int side) throws CameraAccessException {
            this.side = side;
            CameraCharacteristics c = m.getCameraCharacteristics(id);
            Integer to = c.get(CameraCharacteristics.LENS_FACING), stands = c.get(CameraCharacteristics.SENSOR_ORIENTATION);
            mirror = to != null && to == CameraMetadata.LENS_FACING_FRONT;
            this.stands = stands == null ? 0 : stands;
            StreamConfigurationMap all = c.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP);
            if (all == null) throw new IllegalArgumentException();
            // as many points as the screen has across, and no more than a film has: every camera brings so many quickly
            long wide = Math.min(1440, Math.min(Main.app.getResources().getDisplayMetrics().widthPixels, Main.app.getResources().getDisplayMetrics().heightPixels) * 4 / 3);
            live = nearest(all.getOutputSizes(SurfaceHolder.class), wide * wide * 3 / 4);
            Size p = nearest(all.getOutputSizes(ImageFormat.JPEG), 1L << 40);
            film = ImageReader.newInstance(p.getWidth(), p.getHeight(), ImageFormat.JPEG, 1);
            if (reads) {
                Size s = nearest(all.getOutputSizes(ImageFormat.YUV_420_888), POINTS);
                eye = ImageReader.newInstance(s.getWidth(), s.getHeight(), ImageFormat.YUV_420_888, 2);
                if (reader == null) reader = thread("reader", android.os.Process.THREAD_PRIORITY_BACKGROUND);
                eye.setOnImageAvailableListener(this::reads, reader);
            } else eye = null;
            h.post(() -> fits(live));
            film.setOnImageAvailableListener(r -> { try (Image i = r.acquireNextImage()) { photo(i.getPlanes()[0].getBuffer()); } }, t);
            boolean both = ids[0] != null && ids[1] != null, lamp = Boolean.TRUE.equals(c.get(CameraCharacteristics.FLASH_INFO_AVAILABLE));
            has(both ? 1 : 0, lamp ? 1 : 0);
        }
        /** As a whole picture of the camera is: narrower ones are cut out of it. */
        private Size nearest(Size[] all, long points) {
            Size best = null;
            long by = 0;
            for (Size s : all == null ? new Size[0] : all) {
                long n = (long) s.getWidth() * s.getHeight(), far = Math.abs(points - n) + (Math.abs(s.getWidth() * 3 - s.getHeight() * 4) > 16 ? points / 4 : 0);
                if (best == null || far < by) { best = s; by = far; }
            }
            if (best == null) throw new IllegalArgumentException();
            return best;
        }
        /** With the clock, from how the camera sees to how the window stands. */
        private int turned() {
            Main on = Main.on;
            int by = on == null ? 0 : on.getDisplay().getRotation() * 90;
            return (stands + (mirror ? by : 360 - by)) % 360;
        }
        @Override public void onOpened(CameraDevice d) {
            device = d;
            open = this;
            busy = false;
            if (wants != side) { settle(); return; }
            begins();
        }
        private boolean begun;
        /** Both are there: the camera, and the place for what it sees. */
        void begins() {
            if (device == null || begun || place == null || !live.equals(size)) return;
            begun = true;
            CameraDevice d = device;
            List<Surface> to = new ArrayList<>(Arrays.asList(place, film.getSurface()));
            if (eye != null) to.add(eye.getSurface());
            try {
                d.createCaptureSession(to, new CameraCaptureSession.StateCallback() {
                    @Override public void onConfigured(CameraCaptureSession s) { session = s; looks(); if (photo) Camera.this.shoots(); next(); }
                    @Override public void onConfigureFailed(CameraCaptureSession s) { fails(d, 5); }
                }, t);
            } catch (CameraAccessException | IllegalStateException | IllegalArgumentException e) { fails(d, 5); }
        }
        /** It is seen, upright: the system turns it. */
        private int turned = -1;
        void stands() {
            int now = turned();
            if (turned < 0 || now == turned) return;
            turned = now;
            boolean lies = now % 180 == 0;
            sees(lies ? live.getWidth() : live.getHeight(), lies ? live.getHeight() : live.getWidth(), side);
        }
        @Override public void onClosed(CameraDevice d) { over(); if (!failed) settle(); }
        @Override public void onDisconnected(CameraDevice d) { fails(d, 5); }
        @Override public void onError(CameraDevice d, int why) { fails(d, why == ERROR_CAMERA_DISABLED ? 3 : 5); }
        /** It is tried again, but not at once. */
        private boolean failed, over;
        private void fails(CameraDevice d, int why) {
            failed = true;
            session = null;
            d.close();
            // of one that never came nobody says that it is closed
            if (device == null) over();
            say(why);
        }
        private void over() {
            if (over) return;
            over = true;
            if (eye != null) eye.close();
            film.close();
            session = null;
            open = null;
            busy = false;
        }
        void looks() { asks(CameraDevice.TEMPLATE_PREVIEW, place); }
        boolean shoots() { return asks(CameraDevice.TEMPLATE_STILL_CAPTURE, film.getSurface()); }
        /** One picture for whoever looks aside, and the next one when it has been looked at: nothing is made to be thrown away. */
        private void next() { if (eye != null) asks(CameraDevice.TEMPLATE_PREVIEW, eye.getSurface()); }
        private boolean asks(int how, Surface to) {
            if (session == null) return false;
            try {
                CaptureRequest.Builder r = device.createCaptureRequest(how);
                r.addTarget(to);
                r.set(CaptureRequest.FLASH_MODE, light ? CameraMetadata.FLASH_MODE_TORCH : CameraMetadata.FLASH_MODE_OFF);
                if (how == CameraDevice.TEMPLATE_PREVIEW) {
                    if (to == place) session.setRepeatingRequest(r.build(), turned < 0 ? first : null, t);
                    else { r.addTarget(place); session.capture(r.build(), lost, t); }
                    return true;
                }
                r.set(CaptureRequest.JPEG_ORIENTATION, turned());
                r.set(CaptureRequest.JPEG_QUALITY, (byte) 92);
                session.capture(r.build(), again, t);
            } catch (CameraAccessException | IllegalStateException | IllegalArgumentException e) { /* it is on its way out, and somebody says so */ }
            return true;
        }
        /** From the first picture on there is something to be seen; of the others nobody has to know. */
        private final CameraCaptureSession.CaptureCallback first = new CameraCaptureSession.CaptureCallback() {
            @Override public void onCaptureCompleted(CameraCaptureSession s, CaptureRequest r, TotalCaptureResult how) {
                if (turned >= 0) return;
                turned = 360;
                say(2);
                stands();
                looks();
            }
        };
        /** One that does not come, so that the next one is asked for all the same. */
        private final CameraCaptureSession.CaptureCallback lost = new CameraCaptureSession.CaptureCallback() {
            @Override public void onCaptureFailed(CameraCaptureSession s, CaptureRequest r, CaptureFailure why) { next(); }
            @Override public void onCaptureBufferLost(CameraCaptureSession s, CaptureRequest r, Surface to, long nr) { if (to != place) next(); }
        };
        /** A photo that does not come is taken once more, while the camera is there. */
        private final CameraCaptureSession.CaptureCallback again = new CameraCaptureSession.CaptureCallback() {
            @Override public void onCaptureFailed(CameraCaptureSession s, CaptureRequest r, CaptureFailure why) { if (s == session) shoots(); }
            @Override public void onCaptureBufferLost(CameraCaptureSession s, CaptureRequest r, Surface to, long nr) { if (s == session) shoots(); }
        };
        /** On the thread of whoever looks aside. */
        private void reads(ImageReader r) {
            try (Image i = r.acquireLatestImage()) {
                if (i != null && wants == side) { Image.Plane p = i.getPlanes()[0]; looked(p.getBuffer(), p.getRowStride(), i.getWidth(), i.getHeight()); }
            } catch (IllegalStateException e) { /* it was closed meanwhile */ }
            // while the camera makes it, there is a rest
            t.post(this::next);
        }
    }
    private static native void is(int n);
    private static native void has(int both, int light);
    private static native void sees(int w, int h, int side);
    private static native void photo(ByteBuffer file);
    private static native void looked(ByteBuffer light, int row, int w, int h);
}
