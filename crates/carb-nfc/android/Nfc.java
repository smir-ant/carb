package carb.nfc;
import android.content.Intent;
import android.nfc.*;
import android.nfc.tech.*;
import android.provider.Settings;
import carb.rt.*;
import java.io.IOException;
/** While it looks for tags, they come here and not to another app. The system makes the sound. */
final class Nfc implements NfcAdapter.ReaderCallback {
    private static final int ANY = NfcAdapter.FLAG_READER_NFC_A | NfcAdapter.FLAG_READER_NFC_B | NfcAdapter.FLAG_READER_NFC_F | NfcAdapter.FLAG_READER_NFC_V;
    private static final NfcAdapter a = NfcAdapter.getDefaultAdapter(Main.app);
    /** What is to be written on the next tag; tags come on another thread. */
    private static volatile byte[] wish;
    private Nfc() {}
    @Called static int state() { return a == null ? Leave.CANNOT : a.isEnabled() ? Leave.YES : Leave.BUSY; }
    /** Android has no question for this, only the switch. */
    @Called static int ask() {
        if (state() == Leave.BUSY) for (String page : new String[] { Settings.Panel.ACTION_NFC, Settings.ACTION_NFC_SETTINGS }) if (Main.goes(new Intent(page), -1)) break;
        return 0;
    }
    @Called static int work(int on) {
        if (Main.on == null || Main.on.isDestroyed()) return 0;
        if (on != 0) a.enableReaderMode(Main.on, new Nfc(), ANY, null); else a.disableReaderMode(Main.on);
        return 1;
    }

    @Called static int write(byte[] b) { wish = b.length == 0 ? null : b; return 0; }
    @Override public void onTagDiscovered(Tag t) {
        byte[] put = wish;
        Ndef n = Ndef.get(t);
        int kind = kind(t);
        // one that is not made ready for notes may be a ticket: nobody makes it ready here
        boolean done = put != null && n != null && takes(kind) != 0 && write(n, put);
        // the system has read it already
        NdefMessage was = n == null ? null : n.getCachedNdefMessage();
        if (done && wish == put) wish = null;
        held(kind, t.getId(), done ? put : was == null ? null : was.toByteArray(), put == null ? 0 : done ? 1 : 2);
    }
    /** One of the first family says it itself in a byte; the others are told apart by the family, and 32 is there as here: it talks. */
    private static int kind(Tag t) {
        NfcA a = NfcA.get(t);
        return a != null ? a.getSak() & 255 : NfcB.get(t) != null ? IsoDep.get(t) != null ? 288 : 256 : NfcF.get(t) != null ? 512 : NfcV.get(t) != null ? 1024 : 256;
    }
    private static boolean write(Ndef n, byte[] b) {
        try (n) {
            n.connect();
            if (!n.isWritable() || n.getMaxSize() < b.length) return false;
            n.writeNdefMessage(new NdefMessage(b));
            return true;
        } catch (IOException | FormatException | SecurityException e) { return false; /* it was taken away, or does not let anybody write */ }
    }
    private static native void held(int kind, byte[] id, byte[] says, int wrote);
    private static native int takes(int kind);
}
