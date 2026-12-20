/**
 * Phase 0a hello-world jar entry point.
 *
 * Compiled at build time (see docs/BUILDING.md) and packaged as an
 * APK asset; no binary jar is committed. It prints a marker line
 * plus the Java version, then calls System.exit(7) so the checker
 * can prove the exit trap: the app must survive and report code 7.
 */
public class Hello {
    public static void main(String[] args) {
        System.out.println("AINOCRAFT-HELLO-OK");
        System.out.println("java.version=" + System.getProperty("java.version"));
        System.out.println("os.arch=" + System.getProperty("os.arch"));
        System.out.flush();
        System.exit(7);
    }
}
