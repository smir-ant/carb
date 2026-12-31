package carb.lock;
import android.hardware.biometrics.*;
import android.os.CancellationSignal;
import carb.rt.*;
/** The system's own question; the finger never leaves it. */
final class Lock extends BiometricPrompt.AuthenticationCallback {
    private static final int BY = BiometricManager.Authenticators.BIOMETRIC_WEAK | BiometricManager.Authenticators.DEVICE_CREDENTIAL;
    /** As `Said`: 1 it waits, 4 it cannot. */
    @Called static int ask(String why) {
        if (Main.on == null || Main.app.getSystemService(BiometricManager.class).canAuthenticate(BY) != BiometricManager.BIOMETRIC_SUCCESS) return 4;
        new BiometricPrompt.Builder(Main.on).setTitle(why.isEmpty() ? " " : why).setAllowedAuthenticators(BY).build().authenticate(new CancellationSignal(), Main.app.getMainExecutor(), new Lock());
        return 1;
    }
    @Override public void onAuthenticationSucceeded(BiometricPrompt.AuthenticationResult r) { said(2); }
    @Override public void onAuthenticationError(int code, CharSequence why) { said(3); }
    private static native void said(int n);
}
