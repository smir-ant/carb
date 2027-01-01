package carb.tile;
import android.app.*;
import android.content.*;
import android.graphics.drawable.Icon;
import android.os.Build;
import android.service.quicksettings.TileService;
import carb.rt.*;
/**
 * The system binds it each time the shade is opened, and only then may it change how it looks. What it says is asked of the app
 * itself, so nothing is kept here that could be old: after a restart, or when a clock has run out meanwhile.
 */
public final class Tile extends TileService {
    private static final String OPENS = "carb.tile";
    /** The one that is looked at. */
    private static Tile seen;
    private static String name = "";
    /** 0 off, 1 on, 2 it brings a window. */
    private static int does;
    @Called static int begin() {
        Main.parts.add(new Main.Part() { @Override public void front(boolean is) { if (is && Main.on.opened(OPENS) != null) pressed(); } });
        return 0;
    }
    @Called static int keep(String n, int d) { name = n; does = d; if (seen != null) seen.show(); return 0; }
    @Called static int offer(int asks) {
        if (Build.VERSION.SDK_INT < 33) return 0;
        if (asks != 0) Main.app.getSystemService(StatusBarManager.class).requestAddTileService(new ComponentName(Main.app, Tile.class), name, Icon.createWithResource(Main.app, R.drawable.sign), Main.app.getMainExecutor(), r -> {});
        return 1;
    }
    @Override public void onStartListening() { seen = this; look(); }
    @Override public void onStopListening() { seen = null; }
    @Override public void onDestroy() { seen = null; super.onDestroy(); }
    @Override public void onClick() {
        // another app may have been in the shade since, and this one ended
        if (Main.app == null) look();
        if (does != 2) { pressed(); look(); return; }
        Intent i = new Intent(OPENS, null, this, Over.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        if (Build.VERSION.SDK_INT < 34) startActivityAndCollapse(i); else startActivityAndCollapse(PendingIntent.getActivity(this, 0, i, PendingIntent.FLAG_IMMUTABLE));
    }
    private void look() { Away.start(this); Away.did(woke()); show(); }
    private void show() {
        android.service.quicksettings.Tile t = getQsTile();
        if (t == null) return;
        t.setLabel(name);
        t.setState(does == 1 ? android.service.quicksettings.Tile.STATE_ACTIVE : android.service.quicksettings.Tile.STATE_INACTIVE);
        t.updateTile();
    }
    private static native void pressed();
    private static native int woke();
}
