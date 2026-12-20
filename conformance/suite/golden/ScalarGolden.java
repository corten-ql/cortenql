import graphql.GraphQLContext;
import graphql.Scalars;
import graphql.execution.CoercedVariables;
import graphql.execution.values.legacycoercing.LegacyCoercingInputInterceptor;
import graphql.parser.Parser;
import graphql.scalars.ExtendedScalars;
import graphql.schema.GraphQLScalarType;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.Callable;

/**
 * Writes what the scalars of graphql-java do with many inputs. README.md next to this file says how to run it.
 * Operation `variable` is what Viaduct does with the variables of a request.
 * Long, DateTime with an Instant, and BackingData are Viaduct's own and not here.
 */
public class ScalarGolden {
    static final List<GraphQLScalarType> SCALARS = List.of(
        Scalars.GraphQLInt, Scalars.GraphQLFloat, Scalars.GraphQLString, Scalars.GraphQLBoolean, Scalars.GraphQLID,
        ExtendedScalars.GraphQLShort, ExtendedScalars.GraphQLByte, ExtendedScalars.GraphQLBigInteger,
        ExtendedScalars.GraphQLBigDecimal, ExtendedScalars.Date, ExtendedScalars.DateTime, ExtendedScalars.Time);

    /** Numbers as a JSON parser gives them: the smallest integer type that fits, or a double. */
    static final String[] NUMBERS = {
        "0", "1", "-1", "127", "128", "-128", "-129", "32767", "32768", "-32768", "-32769", "2147483647", "2147483648",
        "-2147483648", "-2147483649", "9007199254740993", "9223372036854775807", "9223372036854775808",
        "-9223372036854775808", "-9223372036854775809", "123456789012345678901234567890",
        "0.0", "1.0", "-1.0", "1.5", "-0.5", "0.1", "127.0", "128.0", "2147483648.0", "123.456"};
    static final String[] STRINGS = {
        "", " ", "0", "1", "-1", "+1", "01", "-0", " 1", "1 ", "1.0", "1.5", "1e2", "1E2", "1e-2", "1e+2", ".5", "5.", ".",
        "-", "1e", "0x1", "1_000", "NaN", "Infinity", "-Infinity", "1f", "1d", "abc", "true", "TRUE", "false", "False", "yes",
        "127", "128", "-129", "32768", "2147483648", "9223372036854775807", "9223372036854775808",
        "123456789012345678901234567890", "1e400", "1e-400", "\u0661", "a\"b", "\u00e9",
        "2020-01-01", "2020-1-1", "2020-02-29", "2021-02-29", "2020-13-01", "2020-00-10", "2020-01-32", "0000-01-01",
        "-0001-01-01", "+12020-01-01", "12020-01-01", "20200101", "2020-01-01 ", "9999-12-31",
        "2020-01-01T10:00:00Z", "2020-01-01t10:00:00z", "2020-01-01 10:00:00Z", "2020-01-01T10:00:00", "2020-01-01T10:00Z",
        "2020-01-01T10:00:00.1Z", "2020-01-01T10:00:00.12Z", "2020-01-01T10:00:00.123Z", "2020-01-01T10:00:00.1239Z",
        "2020-01-01T10:00:00.123456789Z", "2020-01-01T10:00:00.1234567891Z", "2020-01-01T10:00:00.Z",
        "2020-01-01T10:00:00+02:00", "2020-01-01T10:00:00-00:00", "2020-01-01T10:00:00+00:00", "2020-01-01T10:00:00+2:00",
        "2020-01-01T10:00:00+0200", "2020-01-01T10:00:00+02", "2020-01-01T10:00:00+18:00", "2020-01-01T10:00:00+18:01",
        "2020-01-01T10:00:00+02:00:30", "2020-01-01T10:00:60Z", "2020-01-01T24:00:00Z", "2020-01-01T25:00:00Z",
        "2020-01-01T10:60:00Z", "2021-02-29T10:00:00Z", "2016-12-31T23:59:60Z",
        "10:00:00Z", "10:00Z", "10:00:00", "10:00:00.1Z", "10:00:00.120Z", "10:00:00.123456789Z", "10:00:00.1234567891Z",
        "10:00:00+02:00", "10:00:00-18:00", "10:00:00+19:00", "24:00:00Z", "23:59:60Z", "1:00:00Z", "10:00:00z"};
    static final String[] LITERALS = {
        "0", "-0", "1", "-1", "127", "128", "-129", "32767", "32768", "2147483647", "2147483648", "-2147483649",
        "9223372036854775808", "123456789012345678901234567890", "0.0", "1.0", "1.5", "1e2", "1E+2", "1e-2", "1e400",
        "-1e400", "1e-400", "0.1", "128.0", "true", "false", "FOO", "[1]", "{a: 1}",
        "\"1\"", "\"1.0\"", "\"1e2\"", "\" 1\"", "\"+1\"", "\"\"", "\"abc\"", "\"true\"", "\"\"\"block\"\"\"",
        "\"\\u00e9\"", "\"2020-01-01\"", "\"2020-1-1\"", "\"2021-02-29\"", "\"2020-01-01T10:00:00Z\"",
        "\"2020-01-01T10:00:00.1234Z\"", "\"2020-01-01T10:00:00\"", "\"10:00:00Z\"", "\"10:00:00.12+02:00\"", "\"10:00\""};

    static Object number(String text) {
        if (text.contains(".")) return Double.valueOf(text);
        BigInteger big = new BigInteger(text);
        if (big.bitLength() < 32) return big.intValue();
        return big.bitLength() < 64 ? (Object) big.longValue() : big;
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

    static String json(Object value) {
        return value instanceof Number || value instanceof Boolean ? value.toString() : quote(value.toString());
    }

    static void write(GraphQLScalarType scalar, String operation, String input, Callable<Object> call) {
        String result;
        try {
            result = "\"output\":" + json(call.call());
        } catch (Exception e) {
            result = "\"error\":" + quote(String.valueOf(e.getMessage()));
        }
        System.out.println("{\"scalar\":\"" + scalar.getName() + "\",\"operation\":\"" + operation + "\",\"input\":"
            + input + "," + result + "}");
    }

    /** The part of Viaduct's `LegacyInputInterceptor` for these scalars. It comes before the variables are parsed. */
    static Object intercepted(GraphQLScalarType scalar, Object value) {
        var context = GraphQLContext.getDefault();
        return scalar == ExtendedScalars.DateTime
            ? scalar.getCoercing().serialize(value, context, Locale.ROOT)
            : LegacyCoercingInputInterceptor.migratesValues().intercept(value, scalar, context, Locale.ROOT);
    }

    static void values(GraphQLScalarType scalar, String input, Object value) {
        var context = GraphQLContext.getDefault();
        write(scalar, "parseValue", input, () -> scalar.getCoercing().parseValue(value, context, Locale.ROOT));
        write(scalar, "variable", input,
            () -> scalar.getCoercing().parseValue(intercepted(scalar, value), context, Locale.ROOT));
        write(scalar, "serialize", input, () -> scalar.getCoercing().serialize(value, context, Locale.ROOT));
    }

    public static void main(String[] arguments) {
        for (var scalar : SCALARS) {
            for (String text : NUMBERS) values(scalar, text, number(text));
            for (String text : STRINGS) values(scalar, quote(text), text);
            values(scalar, "true", true);
            values(scalar, "false", false);
            values(scalar, "[1,\"a\"]", List.of(1, "a"));
            values(scalar, "{\"a\":1}", Map.of("a", 1));
            for (String literal : LITERALS) {
                write(scalar, "parseLiteral", quote(literal), () -> scalar.getCoercing().parseLiteral(
                    Parser.parseValue(literal), CoercedVariables.emptyVariables(), GraphQLContext.getDefault(), Locale.ROOT));
            }
        }
    }
}
