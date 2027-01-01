package carb.secret;
import android.content.SharedPreferences;
import android.security.keystore.*;
import android.util.Base64;
import carb.rt.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import java.util.Arrays;
import java.util.concurrent.*;
import javax.crypto.*;
import javax.crypto.spec.GCMParameterSpec;
/** The key is made in the keystore of the system, in a chip of its own where the phone has one, and never leaves it. */
final class Secret {
    private static final String NAME = "carb.secret", HOW = "AES/GCM/NoPadding";
    /** One after another, and not on the thread that draws: a chip takes its time. */
    private static final Executor t = Away.turn();
    private static SharedPreferences all() { return Main.app.getSharedPreferences(NAME, 0); }
    private static Key key() throws Exception {
        KeyStore s = KeyStore.getInstance("AndroidKeyStore");
        s.load(null);
        Key old = s.getKey(NAME, null);
        if (old != null) return old;
        KeyGenerator g = KeyGenerator.getInstance("AES", "AndroidKeyStore");
        g.init(new KeyGenParameterSpec.Builder(NAME, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT).setBlockModes("GCM").setEncryptionPaddings("NoPadding").setKeySize(256).build());
        return g.generateKey();
    }
    /** As `Said`: 2 it is done, 4 there is none, 6 it cannot. */
    private static void goes(Callable<Integer> c) { t.execute(() -> { int n; try { n = c.call(); } catch (Exception e) { n = 6; } if (n != 0) said(n); }); }
    @Called static int keep(String name, String what) {
        goes(() -> {
            Cipher c = Cipher.getInstance(HOW);
            c.init(Cipher.ENCRYPT_MODE, key());
            byte[] v = c.doFinal(what.getBytes(StandardCharsets.ISO_8859_1)), b = Arrays.copyOf(c.getIV(), 12 + v.length);
            System.arraycopy(v, 0, b, 12, v.length);
            return all().edit().putString(name, Base64.encodeToString(b, 0)).commit() ? 2 : 6;
        });
        return 0;
    }
    @Called static int forget(String name) { goes(() -> all().edit().remove(name).commit() ? 2 : 6); return 0; }
    @Called static int ask(String name) {
        goes(() -> {
            String s = all().getString(name, null);
            if (s == null) return 4;
            byte[] b = Base64.decode(s, 0);
            Cipher c = Cipher.getInstance(HOW);
            try { c.init(Cipher.DECRYPT_MODE, key(), new GCMParameterSpec(128, b, 0, 12)); b = c.doFinal(b, 12, b.length - 12); }
            // brought here from another machine, whose key stayed there: it can be read by nobody any more
            catch (AEADBadTagException | KeyPermanentlyInvalidatedException e) { return 4; }
            came(name, b);
            return 0;
        });
        return 0;
    }
    private static native void said(int n);
    private static native void came(String name, byte[] what);
}
