package carb.files;
import android.app.Activity;
import android.content.*;
import android.content.pm.ProviderInfo;
import android.content.res.AssetFileDescriptor;
import android.database.Cursor;
import android.net.Uri;
import android.os.*;
import android.os.ext.SdkExtensions;
import android.provider.*;
import android.system.*;
import android.view.*;
import android.webkit.MimeTypeMap;
import java.io.*;
import java.util.*;
import java.util.concurrent.Executor;
import carb.rt.*;
/**
 * What other apps give is an address of theirs. Rust reads what is behind it, on a thread for each wish: it may lie in a
 * cloud and never come. The system may end the app while the person chooses; then it is started anew, and has the answer.
 */
final class Files {
    private Files() {}
    /** Our numbers among those of all parts. Each place for a file has one of its own, and under it the file waits for it. */
    private static final int PICK = 0xf11e00, SAVE = 0xf11f00;
    /** As Rust counts them, in `Said` and in `How`. */
    private static final int NOTHING = 0, WAITS = 1, DONE = 2, FAILED = 4, PICKED = 0, DROPPED = 1, SENT = 2;
    /** The last wish; 0: it was one of the app before it was ended. */
    private static int wish, saves;
    private static final Executor disk = Away.turn();
    /** What a thread reads now. */
    private static final ThreadLocal<ParcelFileDescriptor> READS = new ThreadLocal<>();

    @Called static int begin() {
        Main.parts.add(new Main.Part() {
            @Override public void answered(int code, int result, Intent data) { Files.answered(code, result, data); }
            @Override public void front(boolean is) {
                if (!is) return;
                Main.on.getWindow().getDecorView().setOnDragListener(Files::dragged);
                Intent i = Main.on.opened("carb.files.Sent");
                if (i != null) sent(i);
            }
        });
        // nobody has said where to, and nobody will
        File[] old = Main.app.getNoBackupFilesDir().listFiles((d, s) -> s.startsWith("save-"));
        if (old != null) for (File f : old) if (System.currentTimeMillis() - f.lastModified() > 86_400_000) f.delete();
        return 0;
    }
    /** `what`: endings with a comma between them, or a kind; empty: anything. */
    @Called static int pick(int n, String what, int some) {
        Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*").putExtra(Intent.EXTRA_ALLOW_MULTIPLE, some != 0);
        if (what.contains("/")) {
            if (SdkExtensions.getExtensionVersion(Build.VERSION_CODES.R) >= 2) {
                i = new Intent(MediaStore.ACTION_PICK_IMAGES);
                if (some != 0) i.putExtra(MediaStore.EXTRA_PICK_IMAGES_MAX, MediaStore.getPickImagesMaxLimit());
            }
            i.setType(what);
        } else if (!what.isEmpty()) {
            // a cloud may not know what a file is
            Set<String> kinds = new HashSet<>(Set.of("application/octet-stream"));
            for (String e : what.split(",")) kinds.add(kind(e));
            if (!kinds.contains("*/*")) i.putExtra(Intent.EXTRA_MIME_TYPES, kinds.toArray(new String[0]));
        }
        return ask(n, PICK, i);
    }
    /** The file waits on the disk for its place, for the app may not. */
    @Called static int save(int n, String name) {
        int code = SAVE + (saves++ & 0xff);
        File f = waiting(code), part = new File(f.getPath() + ".part");
        disk.execute(() -> {
            try (ParcelFileDescriptor p = ParcelFileDescriptor.open(part, ParcelFileDescriptor.parseMode("wt"))) { if (give(n, p.getFd()) != 0) part.renameTo(f); } catch (IOException e) { part.delete(); }
        });
        String kind = kind(name.substring(name.lastIndexOf('.') + 1));
        return ask(n, code, new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType(kind.equals("*/*") ? "application/octet-stream" : kind).putExtra(Intent.EXTRA_TITLE, name));
    }
    /** The other end of what this thread has read says that this was all. */
    @Called static int whole() { try { READS.get().checkError(); return 1; } catch (IOException e) { return 0; } }

    private static native int begins();
    /** Reads it: from where it stands now, `length` bytes if that is not -1. `size`: what is said of it. */
    private static native int came(String name, int file, long length, long size, int how);
    private static native void text(String title, String text);
    /** Writes what the wish `n` saves into this file. */
    private static native int give(int n, int file);
    /** The wish has come to this; `WAITS`: a file has come, or it has begun. */
    private static native void over(int n, int said);

    private static String kind(String ending) { String k = MimeTypeMap.getSingleton().getMimeTypeFromExtension(ending.toLowerCase(Locale.ROOT)); return k == null ? "*/*" : k; }
    private static File waiting(int code) { return new File(Main.app.getNoBackupFilesDir(), "save-" + (code & 0xff)); }
    private static int ask(int n, int code, Intent i) {
        wish = n;
        // what the system has for this can be missing, or switched off
        return Main.goes(i, code) ? 1 : 0;
    }
    private static void answered(int code, int result, Intent data) {
        boolean pick = code == PICK;
        if (!pick && (code & ~0xff) != SAVE) return;
        List<Uri> all = result == Activity.RESULT_OK && data != null ? addresses(data.getClipData(), data.getData()) : List.of();
        int n = wish != 0 ? wish : begins();
        if (pick && !all.isEmpty()) { bring(n, all, PICKED, null); return; }
        if (pick) over(n, NOTHING);
        else disk.execute(() -> { File f = waiting(code); over(n, all.isEmpty() ? NOTHING : put(f, all.get(0)) ? DONE : FAILED); f.delete(); });
    }
    private static boolean put(File f, Uri to) {
        ContentResolver r = Main.app.getContentResolver();
        boolean begun = false;
        try (InputStream in = new FileInputStream(f); OutputStream out = r.openOutputStream(to, "wt")) { begun = true; FileUtils.copy(in, out); }
        catch (IOException | RuntimeException e) {
            // half a file is none
            if (begun) try { DocumentsContract.deleteDocument(r, to); } catch (IOException | RuntimeException no) { return false; }
            return false;
        }
        return true;
    }
    private static List<Uri> addresses(ClipData c, Uri one) {
        List<Uri> all = new ArrayList<>();
        if (c != null) for (int i = 0; i < c.getItemCount(); i++) if (c.getItemAt(i).getUri() != null) all.add(c.getItemAt(i).getUri());
        if (all.isEmpty() && one != null) all.add(one);
        return all;
    }
    private static boolean dragged(View v, DragEvent e) {
        if (e.getAction() != DragEvent.ACTION_DROP) return true;
        List<Uri> all = addresses(e.getClipData(), null);
        if (all.isEmpty()) return false;
        bring(begins(), all, DROPPED, Main.on.requestDragAndDropPermissions(e));
        return true;
    }
    private static void sent(Intent i) {
        boolean opens = Intent.ACTION_VIEW.equals(i.getAction()), many = Intent.ACTION_SEND_MULTIPLE.equals(i.getAction());
        List<Uri> all = new ArrayList<>();
        String title = "", text = "";
        // whoever has sent it can have put anything in there
        try {
            if (opens) all.add(i.getData());
            else if (many) for (Uri u : i.<Uri>getParcelableArrayListExtra(Intent.EXTRA_STREAM)) all.add(u);
            else all.add(i.getParcelableExtra(Intent.EXTRA_STREAM));
            if (i.getStringExtra(Intent.EXTRA_SUBJECT) != null) title = i.getStringExtra(Intent.EXTRA_SUBJECT);
            if (i.getCharSequenceExtra(Intent.EXTRA_TEXT) != null) text = i.getCharSequenceExtra(Intent.EXTRA_TEXT).toString();
        } catch (RuntimeException e) { all.clear(); }
        all.removeIf(Objects::isNull);
        if (!all.isEmpty()) bring(begins(), all, SENT, null); else if (!text.isEmpty()) text(title, text);
    }

    private static void bring(int n, List<Uri> all, int how, DragAndDropPermissions may) {
        over(n, WAITS);
        new Thread(() -> {
            int worst = NOTHING;
            for (Uri u : all) { worst = Math.max(worst, read(u, how)); over(n, WAITS); }
            if (may != null) may.release();
            over(n, worst);
        }).start();
    }
    private static int read(Uri u, int how) {
        ContentResolver r = Main.app.getContentResolver();
        String last = u.getLastPathSegment(), name = last == null ? "" : last, of = String.valueOf(u.getAuthority());
        // our own files we could read, and who has sent the address could not
        ProviderInfo p = Main.app.getPackageManager().resolveContentProvider(of.substring(of.lastIndexOf('@') + 1), 0);
        if (!"content".equals(u.getScheme()) || p != null && p.packageName.equals(Main.app.getPackageName())) return FAILED;
        long size = -1;
        try (Cursor c = r.query(u, new String[] { OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE }, null, null, null)) {
            if (c.moveToFirst()) {
                int a = c.getColumnIndex(OpenableColumns.DISPLAY_NAME), b = c.getColumnIndex(OpenableColumns.SIZE);
                if (a >= 0 && !c.isNull(a)) name = c.getString(a);
                if (b >= 0 && !c.isNull(b)) size = c.getLong(b);
            }
        } catch (RuntimeException e) { size = -1; }
        try (AssetFileDescriptor f = r.openAssetFileDescriptor(u, "r")) {
            // a file within another one
            if (f.getStartOffset() > 0) Os.lseek(f.getFileDescriptor(), f.getStartOffset(), OsConstants.SEEK_SET);
            READS.set(f.getParcelFileDescriptor());
            return came(name, f.getParcelFileDescriptor().getFd(), f.getLength(), size, how);
        } catch (IOException | ErrnoException | RuntimeException e) { return FAILED; }
    }
}
