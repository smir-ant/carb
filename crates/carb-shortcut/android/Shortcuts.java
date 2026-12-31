package carb.shortcut;
import android.content.Intent;
import android.content.pm.*;
import android.graphics.Bitmap;
import android.graphics.drawable.Icon;
import android.os.PersistableBundle;
import java.nio.IntBuffer;
import java.util.*;
import carb.rt.*;
/**
 * The system keeps them, whatever becomes of the app; so it is told only what it does not have. With them it keeps how each is
 * opened, and a new version of the app may open it in another way: each version lies in a folder of its own, and tells anew.
 */
final class Shortcuts {
    private Shortcuts() {}
    private static final String OPENS = "carb.shortcut";
    private static final List<ShortcutInfo> all = new ArrayList<>();
    private static PersistableBundle mark;

    private static boolean begun;

    /** One after another: a person may choose one language and then another one. */
    @Called static int tell(int n) {
        if (!begun) Main.parts.add(new Main.Part() {
            @Override public void front(boolean is) {
                Intent i = is ? Main.on.opened(OPENS) : null;
                if (i != null) opened(i.getIntExtra(OPENS, -1));
            }
        });
        begun = true;
        new Thread(() -> { synchronized (all) {
            ShortcutManager m = Main.app.getSystemService(ShortcutManager.class);
            String is = n + Main.app.getPackageCodePath();
            for (ShortcutInfo s : m.getDynamicShortcuts()) if (s.getExtras() != null && is.equals(s.getExtras().getString(OPENS))) return;
            mark = new PersistableBundle();
            mark.putString(OPENS, is);
            draw(Math.round(108 * Main.app.getResources().getDisplayMetrics().density));
            m.setDynamicShortcuts(all);
            all.clear();
        } }).start();
        return 0;
    }
    @Called static int add(int id, String name, int[] px, int wide) {
        Bitmap b = Bitmap.createBitmap(wide, px.length / wide, Bitmap.Config.ARGB_8888);
        b.copyPixelsFromBuffer(IntBuffer.wrap(px));
        all.add(new ShortcutInfo.Builder(Main.app, Integer.toString(id)).setShortLabel(name).setIcon(Icon.createWithAdaptiveBitmap(b)).setRank(all.size()).setExtras(mark)
            .setIntent(Main.own(Main.app, OPENS).putExtra(OPENS, id)).build());
        return 0;
    }
    private static native void opened(int id);
    private static native void draw(int side);
}
