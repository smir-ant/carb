package carb.share;
import android.content.*;
import android.net.Uri;
import java.io.*;
import java.util.*;
import carb.rt.*;
/** The chooser, and the programs for addresses. */
final class Share {
    private Share() {}
    private static final long DAY = 86_400_000;
    private static int count;

    @Called static int text(String s) { return choose(new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, s)); }
    /** Whoever gets it reads it later, maybe when this app has ended. */
    @Called static int file(String name, String kind, byte[] all) {
        // two in one millisecond are two
        long now = System.currentTimeMillis(), n = now * 1000 + count++ % 1000;
        new Thread(() -> {
            File room = Shared.room();
            room.mkdirs();
            File[] old = room.listFiles();
            if (old != null) for (File f : old) if (now - f.lastModified() > DAY) f.delete();
            try (OutputStream out = new FileOutputStream(new File(room, Long.toString(n)))) { out.write(all); } catch (IOException e) { return; }
            Uri u = Shared.address(n, kind, name);
            Intent i = new Intent(Intent.ACTION_SEND).setType(kind).putExtra(Intent.EXTRA_STREAM, u).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            // the right to read goes with this one
            i.setClipData(new ClipData(name, new String[] { kind }, new ClipData.Item(u)));
            Main.app.getMainExecutor().execute(() -> choose(i));
        }).start();
        return 0;
    }
    /** 0: there is no program for it. */
    @Called static int show(String address) {
        Uri u = Uri.parse(address);
        // a number is not dialled, and a letter not sent, before the person says so there
        String does = Map.of("tel", Intent.ACTION_DIAL, "mailto", Intent.ACTION_SENDTO, "sms", Intent.ACTION_SENDTO).getOrDefault(u.getScheme(), Intent.ACTION_VIEW);
        return Main.goes(new Intent(does, u), -1) ? 1 : 0;
    }
    private static int choose(Intent i) {
        // an app that takes what others send does not take its own
        return Main.goes(Intent.createChooser(i, null).putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, new ComponentName[] { new ComponentName(Main.app, "carb.files.Sent") }), -1) ? 1 : 0;
    }
}
