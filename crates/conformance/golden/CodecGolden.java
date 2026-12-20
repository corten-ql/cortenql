import com.google.common.net.UrlEscapers;
import java.net.URLDecoder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Base64;
import java.util.List;
import java.util.Random;
import java.util.concurrent.Callable;
import kotlin.text.StringsKt;

/**
 * Writes what `GlobalIDCodecDefault` and `OffsetCursorCodec` of upstream do with many texts. They are a few calls of
 * the JDK, Guava and the standard library of Kotlin, which are the same calls here. README.md next to this file says
 * how to run it.
 */
public class CodecGolden {
    static final Random RANDOM = new Random(1);
    /** What the codecs treat specially, and text of one to four bytes. */
    static final String[] PARTS = {
        "a", "B", "7", "0", ":", "%", "+", " ", "/", "=", "-", "_", ".", "*", "~", "(", "&", "\u0000", "\n", "\u00e9",
        "\u0663", "\uff11", "\u20ac", "\ud83d\ude00", "%41", "%c3%a9", "%C3", "%2", "%zz", "%-1", "%+1", "%%", "%\uff11\uff11"};
    static final String[] TYPES = {"", "User", "a:b", "\u00e9", "A B", "x%41"};
    static final String[] OFFSETS = {
        "0", "1", "42", "2147483647", "2147483648", "-1", "-0", "+5", "05", "", "-", "+", " 5", "5 ", "1.0", "\u0663",
        "\uff11\uff12", "a", "5:", "5:6", "99999999999999999999", "0x1", "1_0"};

    static String text() {
        StringBuilder text = new StringBuilder();
        for (int i = RANDOM.nextInt(7); i > 0; i--) text.append(PARTS[RANDOM.nextInt(PARTS.length)]);
        return text.toString();
    }

    static String quote(String text) {
        StringBuilder out = new StringBuilder("\"");
        for (char c : text.toCharArray()) {
            if (c == '"' || c == '\\') out.append('\\').append(c);
            else if (c < 32 || c > 126) out.append(String.format("\\u%04x", (int) c));
            else out.append(c);
        }
        return out.append('"').toString();
    }

    static void write(String operation, List<String> input, Callable<List<String>> call) {
        String result;
        try {
            result = list(call.call());
        } catch (IllegalArgumentException e) {
            result = "null";
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
        System.out.println("{\"operation\":\"" + operation + "\",\"input\":" + list(input) + ",\"output\":" + result + "}");
    }

    static String list(List<String> items) {
        return "[" + String.join(",", items.stream().map(CodecGolden::quote).toList()) + "]";
    }

    static String encodeId(String type, String id) {
        return Base64.getEncoder().encodeToString(
            (type + ":" + UrlEscapers.urlFormParameterEscaper().escape(id)).getBytes(StandardCharsets.UTF_8));
    }

    static List<String> decodeId(String id) throws Exception {
        String decoded = StringsKt.decodeToString(Base64.getDecoder().decode(id));
        List<String> parts = StringsKt.split(decoded, new String[] {":"}, false, 2);
        if (parts.size() != 2) throw new IllegalArgumentException();
        return List.of(parts.get(0), URLDecoder.decode(parts.get(1), "UTF-8"));
    }

    static List<String> decodeCursor(String cursor) {
        String decoded = new String(Base64.getUrlDecoder().decode(cursor), StandardCharsets.UTF_8);
        List<String> parts = StringsKt.split(decoded, new String[] {":"}, false, 0);
        if (parts.size() != 3 || !parts.get(0).equals("__viaduct") || !parts.get(1).equals("idx")) {
            throw new IllegalArgumentException();
        }
        Integer offset = StringsKt.toIntOrNull(parts.get(2));
        if (offset == null || offset < 0) throw new IllegalArgumentException();
        return List.of(offset.toString());
    }

    /** The text, and what it becomes with other padding or with a mistake. */
    static List<String> variants(String encoded) {
        String bare = encoded.replace("=", "");
        List<String> all = new ArrayList<>(List.of(encoded, bare, bare + "=", bare + "==", bare + "===", encoded + "A", encoded + "\n"));
        String characters = "AQgwz09+/-_=\u00e9 .";
        for (int i = 0; i < 3; i++) {
            StringBuilder changed = new StringBuilder(encoded.isEmpty() ? "A" : encoded);
            changed.setCharAt(RANDOM.nextInt(changed.length()), characters.charAt(RANDOM.nextInt(characters.length())));
            all.add(changed.toString());
        }
        all.add(encoded.substring(0, RANDOM.nextInt(encoded.length() + 1)));
        return all;
    }

    static String base64(Base64.Encoder encoder, String text) {
        return encoder.encodeToString(text.getBytes(StandardCharsets.UTF_8));
    }

    public static void main(String[] arguments) {
        for (int i = 0; i < 400; i++) {
            String type = TYPES[RANDOM.nextInt(TYPES.length)];
            String id = text();
            write("encode_id", List.of(type, id), () -> List.of(encodeId(type, id)));
            // Also an ID that was not escaped, which a client can send.
            String given = i % 2 == 0 ? encodeId(type, id) : base64(Base64.getEncoder(), text());
            for (String variant : variants(given)) write("decode_id", List.of(variant), () -> decodeId(variant));
        }
        Base64.Encoder encoder = Base64.getUrlEncoder().withoutPadding();
        for (String offset : OFFSETS) {
            for (String prefix : new String[] {"__viaduct:idx:", "__viaduct:", "viaduct:idx:", "__viaduct:idx"}) {
                for (String variant : variants(base64(encoder, prefix + offset))) {
                    write("decode_cursor", List.of(variant), () -> decodeCursor(variant));
                }
            }
        }
        for (int offset : new int[] {0, 1, 9, 10, 99, 100, 12345, Integer.MAX_VALUE}) {
            write("encode_cursor", List.of("" + offset), () -> List.of(base64(encoder, "__viaduct:idx:" + offset)));
        }
        for (int i = 0; i < 200; i++) {
            String any = text();
            write("decode_id", List.of(any), () -> decodeId(any));
            write("decode_cursor", List.of(any), () -> decodeCursor(any));
        }
    }
}
