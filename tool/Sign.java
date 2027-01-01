import com.android.apksig.*;
import com.android.apksig.util.*;
import java.nio.*;
import java.nio.file.*;
import java.security.*;
import java.security.cert.X509Certificate;
import java.util.List;
/**
 * The block of signatures for a package: `keys least-android package block`; or a bundle for Google Play, signed: `keys bundle signed`. The password of the keys is in `CARB_KEY_PASSWORD`; the key for
 * trying out has one that everybody knows. Android's own library makes the block; its command would also put up to 4095 empty bytes before it, which
 * only fs-verity asks for, and has no word against that.
 */
final class Sign {
    public static void main(String[] a) throws Exception {
        String said = System.getenv("CARB_KEY") == null ? "android" : System.getenv("CARB_KEY_PASSWORD");
        char[] word = said.toCharArray();
        KeyStore keys;
        try { keys = KeyStore.getInstance(Path.of(a[0]).toFile(), word); }
        catch (java.io.IOException e) { System.err.println(a[0] + ": no file with keys, or its password is another one"); System.exit(1); return; }
        var names = java.util.Collections.list(keys.aliases()).stream().filter(n -> { try { return keys.isKeyEntry(n); } catch (KeyStoreException e) { return false; } }).toList();
        // which of them it was the last time nobody would know, and an app signed with another one is another app
        if (names.size() != 1) { System.err.println(a[0] + ": it has to hold one key, and holds " + names.size()); System.exit(1); }
        String name = names.get(0);
        var key = (PrivateKey) keys.getKey(name, word);
        var who = (X509Certificate) keys.getCertificate(name);
        if (a.length == 3) {
            // by any other key Google Play takes none
            if (key instanceof java.security.interfaces.RSAKey k && k.getModulus().bitLength() >= 2048) try (var from = new java.util.zip.ZipFile(a[1]); var to = Files.newOutputStream(Path.of(a[2]))) {
                new jdk.security.jarsigner.JarSigner.Builder(key, java.security.cert.CertificateFactory.getInstance("X.509").generateCertPath(List.of(who))).build().sign(from, to);
            }
            return;
        }
        var config = new DefaultApkSignerEngine.SignerConfig.Builder("carb", key, List.of(who)).build();
        var engine = new DefaultApkSignerEngine.Builder(List.of(config), Integer.parseInt(a[1]))
            .setV1SigningEnabled(false).setV2SigningEnabled(false).setV3SigningEnabled(true).build();
        ByteBuffer all = ByteBuffer.wrap(Files.readAllBytes(Path.of(a[2]))).order(ByteOrder.LITTLE_ENDIAN);
        // the package has no comment, so its end record is the last 22 bytes
        int end = all.capacity() - 22, directory = all.getInt(end + 16);
        var made = engine.outputZipSections(part(all, 0, directory), part(all, directory, end), part(all, end, all.capacity()));
        Files.write(Path.of(a[3]), made.getApkSigningBlock());
    }
    private static DataSource part(ByteBuffer b, int from, int to) { return DataSources.asDataSource(b.slice(from, to - from)); }
}
