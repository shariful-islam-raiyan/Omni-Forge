// hello-java's one service component.
//
// Genuinely compiled by a real `javac` into real `.class` bytecode before
// this ever runs (see the java-backend adapter), then run directly with a
// real `java -cp <dir> Service <run-config.json>` -- not interpreted as
// source, not simulated. Invoked (after compilation) as:
//
//   java -cp <dir> Service <run-config.json>
//
// where <run-config.json> holds this component's merged inputs.
//
// Deliberately dependency-free (no Maven/Gradle build, no JSON library)
// -- hand-rolls its own tiny, line-oriented read of the two flat fields
// this component declares, the same "no external dependency for one
// small source file" choice rust-backend's own example makes.
import java.io.FileReader;
import java.io.Reader;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class Service {
    public static void main(String[] args) throws Exception {
        String greeting = "Hello from the OmniForge java-backend adapter.";
        int count = 1;

        if (args.length > 0) {
            String json = readFile(args[0]);
            String g = extractString(json, "greeting");
            if (g != null) {
                greeting = g;
            }
            Integer c = extractInt(json, "count");
            if (c != null) {
                count = c;
            }
        }

        for (int i = 1; i <= count; i++) {
            System.out.printf("[%d/%d] %s%n", i, count, greeting);
        }
    }

    private static String readFile(String path) throws Exception {
        StringBuilder sb = new StringBuilder();
        try (Reader r = new FileReader(path)) {
            int c;
            while ((c = r.read()) != -1) {
                sb.append((char) c);
            }
        }
        return sb.toString();
    }

    private static String extractString(String json, String key) {
        Matcher m = Pattern.compile("\"" + key + "\"\\s*:\\s*\"((?:[^\"\\\\]|\\\\.)*)\"").matcher(json);
        if (!m.find()) {
            return null;
        }
        return m.group(1).replace("\\\"", "\"").replace("\\\\", "\\");
    }

    private static Integer extractInt(String json, String key) {
        Matcher m = Pattern.compile("\"" + key + "\"\\s*:\\s*(-?\\d+)").matcher(json);
        if (!m.find()) {
            return null;
        }
        return Integer.parseInt(m.group(1));
    }
}
