//! Compares the answers of the two apps to the same request.
use std::collections::BTreeMap;

use base64::prelude::{Engine as _, BASE64_STANDARD, BASE64_URL_SAFE, BASE64_URL_SAFE_NO_PAD};
use serde_json::{json, Map, Value};

/// Two answers are the same, or they differ for a known reason, or they should not differ.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// The answers are the same.
    Same,
    /// Why they differ, which is a decision or a mistake of Viaduct. The README has more about each reason.
    Known(&'static str),
    /// What differs.
    Different(String),
}

/// Compares what Viaduct answered to the request with what CortenQL answered.
pub fn compare(request: &Value, viaduct: &Value, cortenql: &Value) -> Verdict {
    if let Some(reason) = known(request, viaduct, cortenql) {
        return Verdict::Known(reason);
    }
    let answer = |answer| without_values(whole(&by_value(answer)));
    let (expected, actual) = (answer(viaduct), answer(cortenql));
    let ((expected_errors, expected_hidden), (actual_errors, actual_hidden)) = (errors(&expected), errors(&actual));
    // An error that only Viaduct has would say why it has no data. It can lack some of ours, for fields that it lost too.
    let mut their_errors = expected_errors.iter().chain(&expected_hidden);
    let has_no_reason = their_errors.all(|error| actual_errors.contains(error) || actual_hidden.contains(error));
    let loses_all_data = expected["failure"].is_null() && expected["data"].is_null() && !actual["data"].is_null();
    if loses_all_data && has_no_reason && request["runs_again"] == true && has_null_condition(request) {
        return Verdict::Known("Viaduct loses all data without an error for a null in `@skip` or `@include`");
    }
    // As text, since the order of the fields matters too.
    let mut parts = vec![
        ("failure", expected["failure"].to_string(), actual["failure"].to_string()),
        ("data", expected["data"].to_string(), actual["data"].to_string()),
        ("errors", expected_errors.join("\n"), actual_errors.join("\n")),
    ];
    if !expected_hidden.iter().any(|error| actual_hidden.contains(error)) {
        // Which ones there are depends on time, but one of them is the reason for the null.
        parts.push(("errors below a null", expected_hidden.join("\n"), actual_hidden.join("\n")));
    }
    if expected_errors.is_empty() && expected_hidden.is_empty() {
        // After an error, it depends on time which resolvers still start.
        parts.push(("calls of resolvers", calls(&expected).join(", "), calls(&actual).join(", ")));
    }
    parts.push(("deferred parts", expected["pending"].to_string(), actual["pending"].to_string()));
    parts.retain(|(_, expected, actual)| expected != actual);
    match parts.into_iter().next() {
        None => Verdict::Same,
        Some((part, theirs, ours)) => {
            // The errors say why something else differs.
            let messages = |whole: &Value| {
                let errors = whole["errors"].as_array().into_iter().flatten();
                errors.map(|error| format!("\n      {} at {}", error["message"], error["path"])).collect::<String>()
            };
            let (their_errors, our_errors) = (messages(&expected), messages(&actual));
            Verdict::Different(format!(
                "{part}\n    Viaduct:  {theirs}{their_errors}\n    CortenQL: {ours}{our_errors}"
            ))
        }
    }
}

/// The reason why the answers differ, if it is a known one.
///
/// An error of CortenQL alone is no reason, since a mistake of CortenQL could give the same one. The request must have what
/// the error is about.
fn known(request: &Value, viaduct: &Value, cortenql: &Value) -> Option<&'static str> {
    let failure = viaduct["failure"].as_str().unwrap_or_default();
    let errors = |answer: &Value| whole(answer)["errors"].to_string();
    let (theirs, ours) = (errors(viaduct), errors(cortenql));
    let nulls = [
        "OneOfNullValueException",
        "NonNullableValueCoercedAsNullException",
        "Boolean.booleanValue",
        "Could not collect selection",
    ];
    let refuses_null = |errors: &str| errors.contains("has coerced Null value for NonNull type");
    if nulls.iter().any(|it| failure.contains(it) || theirs.contains(it)) || refuses_null(&theirs) {
        Some("Viaduct gives no response, or only a part of it, for some nulls in variables")
    } else if failure.contains("StackOverflowError") {
        Some("Viaduct gives no response for fragments that contain themselves")
    } else if theirs.contains("Parent job is Completed") {
        Some("Viaduct sometimes fails if a selective resolver runs again")
    } else if refuses_null(&ours) && has_null(request) {
        // Viaduct has another message for one in a list. If resolvers run again, it can lose a node without an error.
        Some("CortenQL has an error for a null in a variable, and Viaduct another one or none")
    } else if refuses_only(cortenql, "has an invalid value: Expected ", |error| has_other_type(request, error))
        && !theirs.contains("has an invalid value")
    {
        Some("Viaduct converts variables of another type, such as a number for a String")
    } else if refuses_only(cortenql, "' is not a valid ", |error| has_wrong_date_or_time(request, error)) {
        Some("CortenQL reads dates and times by RFC 3339, and Viaduct as Java does")
    } else if theirs.contains("Could not parse selections _rfr_") {
        Some("Viaduct refuses a reference to a root field if nothing is selected in it")
    } else if refuses_only(cortenql, "is an ID of the type", is_id_of_other_type) {
        Some("CortenQL refuses a global ID of another type, and Viaduct gives it to the resolver")
    } else if refuses_only(cortenql, "A required value could not be read", |_| has_review_without_rating(request)) {
        Some("CortenQL denies access if a check misses a field, and Viaduct lets the check read null")
    } else if keeps_other_nodes(viaduct, cortenql) {
        Some("A wrong ID in `nodes` is an error of its item, and Viaduct fails the whole list")
    } else if stops_after_failure(viaduct, cortenql) {
        Some("`ctx.mutation` stops after a failed mutation of a non-null type, and Viaduct runs the others")
    } else {
        None
    }
}

/// Whether the request can lead to the review without a rating, which the check of all reviews requires. Only `failItems`
/// gives one.
fn has_review_without_rating(request: &Value) -> bool {
    request["query"].as_str().is_some_and(|query| query.contains("failItems"))
}

/// Whether the resolver of `pipeline` got to its `bump(by: 13)`, which always fails, and only Viaduct ran the
/// `bump(by: 2)` after it.
fn stops_after_failure(viaduct: &Value, cortenql: &Value) -> bool {
    let count = |answer: &Value, line: &str| {
        answer["log"].as_array().into_iter().flatten().filter(|it| it.as_str() == Some(line)).count()
    };
    let fails = count(cortenql, "Mutation.bump 13");
    let is_left_out = count(viaduct, "Mutation.bump 2").checked_sub(count(cortenql, "Mutation.bump 2"));
    fails > 0 && is_left_out.is_some_and(|left_out| (1..=fails).contains(&left_out))
}

/// Whether Viaduct has an error about a wrong ID at a list, and CortenQL has the same one at an item of that list.
fn keeps_other_nodes(viaduct: &Value, cortenql: &Value) -> bool {
    let (theirs, ours) = (whole(&by_value(viaduct)), whole(&by_value(cortenql)));
    let errors = |answer: &Value| answer["errors"].as_array().cloned().unwrap_or_default();
    let ours = errors(&ours);
    errors(&theirs).iter().any(|error| {
        let is_about_id = error["message"].as_str().is_some_and(|message| {
            message.contains("Failed to deserialize GlobalID") || message.contains("Expected GlobalId")
        });
        is_about_id
            && ours.iter().filter(|our| our["message"] == error["message"]).any(|our| {
                let (item, list) = (our["path"].as_array(), error["path"].as_array());
                item.zip(list).is_some_and(|(item, list)| {
                    item.split_last().is_some_and(|(index, path)| index.is_number() && path == &list[..])
                })
            })
    })
}

/// Whether the answer has errors with the text, and all of them are right.
fn refuses_only(answer: &Value, text: &str, is_right: impl Fn(&str) -> bool) -> bool {
    let answer = whole(answer);
    let messages = answer["errors"].as_array().into_iter().flatten().filter_map(|error| error["message"].as_str());
    let mut errors = messages.filter(|message| message.contains(text)).peekable();
    errors.peek().is_some() && errors.all(is_right)
}

/// Whether the ID in `"…" is an ID of the type Book and not of Author` is one of a book, and a book is not an author.
fn is_id_of_other_type(error: &str) -> bool {
    let parts = || {
        let (id, types) = error.split_once("Invalid GlobalID: \"")?.1.split_once("\" is an ID of the type ")?;
        let (actual, expected) = types.split_once(" and not of ")?;
        Some((String::from_utf8(BASE64_STANDARD.decode(id).ok()?).ok()?, actual, expected))
    };
    parts().is_some_and(|(id, actual, expected)| {
        let fits = match expected {
            "Titled" => ["Book", "Magazine", "Pamphlet"].contains(&actual),
            expected => actual == expected,
        };
        id.split(':').next() == Some(actual) && !fits
    })
}

/// Whether the text in `… '10:15Z' is not a valid time with an offset, such as '10:15:30Z'` is in the request, and is not
/// one that RFC 3339 allows.
fn has_wrong_date_or_time(request: &Value, error: &str) -> bool {
    let parts = || {
        let (before, after) = error.split_once("' is not a valid ")?;
        // The message for a literal has a sentence of its own before this one, which names the type in quotes.
        let (text, what) = match after.split_once("' - '") {
            Some((_, detail)) => detail.split_once("' is not a valid ")?,
            None => (before.rsplit_once('\'')?.1, after),
        };
        Some((text.to_owned(), what.split_once(", such as")?.0))
    };
    parts().is_some_and(|(text, what)| {
        let is_valid = match what {
            "date" => text.len() == 10 && text.parse::<chrono::NaiveDate>().is_ok(),
            "time with an offset" => chrono::DateTime::parse_from_rfc3339(&format!("1970-01-01T{text}")).is_ok(),
            _ => chrono::DateTime::parse_from_rfc3339(&text).is_ok(),
        };
        !is_valid && (request["query"].to_string() + &request["variables"].to_string()).contains(&text)
    })
}

/// Whether the variable in `Variable 'v' has an invalid value: Expected a string, but it was a number` has a number, and a
/// number is not a string.
fn has_other_type(request: &Value, error: &str) -> bool {
    fn has(value: &Value, is_type: &dyn Fn(&Value) -> bool) -> bool {
        is_type(value)
            || value.as_array().is_some_and(|items| items.iter().any(|item| has(item, is_type)))
            || value.as_object().is_some_and(|fields| fields.values().any(|field| has(field, is_type)))
    }
    let parts = || {
        let (variable, types) = error.split_once('\'')?.1.split_once('\'')?;
        let (expected, actual) = types.split_once("Expected ")?.1.split_once(", but it was ")?;
        Some((variable, expected, actual))
    };
    parts().is_some_and(|(variable, expected, actual)| {
        let value = &request["variables"][variable];
        match actual {
            "a string" => expected != actual && has(value, &Value::is_string),
            "a boolean" => expected != actual && has(value, &Value::is_boolean),
            "an object" => has(value, &Value::is_object),
            "a list" => has(value, &Value::is_array),
            _ => expected != "a number" && has(value, &Value::is_number),
        }
    })
}

/// Whether the request has a null: one in a variable or in the query, or a variable without a value.
fn has_null(request: &Value) -> bool {
    let (query, variables) = (request["query"].as_str().unwrap_or_default(), &request["variables"]);
    // `$x: Int` with nothing in `variables`. A definition ends where the next one starts, or at the bracket.
    let has_no_value = |part: &str| {
        let Some((name, definition)) = part.split_once(':') else { return false };
        let is_definition = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        let has_default = definition.split(')').next().is_some_and(|definition| definition.contains('='));
        is_definition && !has_default && variables.get(name).is_none()
    };
    query.contains("null") || variables.to_string().contains("null") || query.split('$').skip(1).any(has_no_value)
}

/// Whether a variable of a `@skip` or an `@include` is null.
fn has_null_condition(request: &Value) -> bool {
    let query = request["query"].as_str().unwrap_or_default();
    let mut variables = request["variables"].as_object().into_iter().flatten();
    variables.any(|(name, value)| value.is_null() && query.contains(&format!("(if: ${name})")))
}

/// The response, or the failure if there is none, with the log.
fn whole(answer: &Value) -> Value {
    let mut whole = match (&answer["response"], answer["payloads"].as_array()) {
        (_, Some(payloads)) => merged(payloads),
        (Value::Null, _) => json!({ "failure": answer["failure"] }),
        (response, _) => response.clone(),
    };
    whole["log"] = answer["log"].clone();
    whole
}
/// Puts the payloads of `@defer` into one response. `pending` has the parts that the first payload announces, and those
/// that fail. Whether a part inside a deferred part is announced depends on time, since it may be there already.
fn merged(payloads: &[Value]) -> Value {
    let mut data = payloads[0]["data"].clone();
    let mut errors: Vec<Value> = Vec::new();
    let mut parts: BTreeMap<String, Value> = BTreeMap::new();
    let mut pending = Vec::new();
    for payload in payloads {
        let list = |name: &str| payload[name].as_array().cloned().unwrap_or_default();
        errors.extend(list("errors"));
        for part in list("pending") {
            if payload == &payloads[0] {
                pending.push(json!([part["path"], part["label"]]).to_string());
            }
            parts.insert(part["id"].to_string(), part);
        }
        for part in list("incremental") {
            errors.extend(part["errors"].as_array().cloned().unwrap_or_default());
            let path = parts[&part["id"].to_string()]["path"].as_array().into_iter().chain(part["subPath"].as_array());
            let place = path.flatten().fold(&mut data, |place, step| match step.as_u64() {
                Some(index) => &mut place[index as usize],
                None => &mut place[step.as_str().expect("a step is an index or a name")],
            });
            merge(place, &part["data"]);
        }
        for part in list("completed") {
            if part["errors"].is_array() {
                errors.extend(part["errors"].as_array().cloned().unwrap_or_default());
                pending.push(format!("failed {}", parts[&part["id"].to_string()]["path"]));
            }
        }
    }
    pending.sort();
    // The order of the fields depends on which part comes first.
    json!({ "data": sorted(&data), "errors": errors, "pending": pending })
}
fn merge(into: &mut Value, more: &Value) {
    match (into, more) {
        (Value::Object(into), Value::Object(more)) => {
            for (name, value) in more {
                merge(into.entry(name.clone()).or_insert(Value::Null), value);
            }
        }
        (Value::Array(into), Value::Array(more)) => {
            into.iter_mut().zip(more).for_each(|(into, more)| merge(into, more));
        }
        (into, more) => *into = more.clone(),
    }
}
fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let sorted: BTreeMap<_, _> = fields.iter().map(|(name, value)| (name.clone(), sorted(value))).collect();
            Value::Object(sorted.into_iter().collect())
        }
        Value::Array(items) => items.iter().map(sorted).collect(),
        value => value.clone(),
    }
}

/// The errors as sorted text, first those of fields that are in the data. The others are below a null, where the schema
/// excludes a null. The two engines stop at different moments after that.
fn errors(whole: &Value) -> (Vec<String>, Vec<String>) {
    let is_in_data = |error: &Value| {
        let mut place = Some(&whole["data"]);
        for step in error["path"].as_array().into_iter().flatten() {
            place = match place {
                None | Some(Value::Null) => return false,
                Some(Value::Array(items)) => step.as_u64().and_then(|index| items.get(index as usize)),
                Some(value) => step.as_str().and_then(|name| value.get(name)),
            };
        }
        place.is_some()
    };
    let text = |errors: Vec<&Value>| {
        let mut errors: Vec<_> = errors.into_iter().map(|error| sorted(error).to_string()).collect();
        errors.sort();
        errors
    };
    let (seen, hidden) = whole["errors"].as_array().into_iter().flatten().partition(|error| is_in_data(error));
    (text(seen), text(hidden))
}

/// The answer without what its errors say about a value that does not fit its type. Viaduct names classes of Java there,
/// as in `with value 'IntValue{value=1}' is not a valid 'String' - …`, and CortenQL has words of its own.
fn without_values(mut answer: Value) -> Value {
    for error in answer["errors"].as_array_mut().into_iter().flatten() {
        let Some(Value::String(text)) = error.get_mut("message") else { continue };
        for start in [" with value '", "Bad default value '", "' has an invalid value: "] {
            text.truncate(text.find(start).map_or(text.len(), |at| at + start.len()));
        }
    }
    answer
}

/// The log without what depends on time: how often and for which fields a selective resolver runs again. With mutations,
/// it has each node once, since CortenQL loads a node again after a mutation and Viaduct does not.
fn calls(whole: &Value) -> Vec<&str> {
    let depends_on_time = ["Magazine ", "Pamphlet ", "Query.feature"];
    let lines = whole["log"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let mut lines: Vec<_> = lines.filter(|line| !depends_on_time.iter().any(|it| line.starts_with(it))).collect();
    lines.sort_unstable();
    if lines.iter().any(|line| line.starts_with("Mutation.")) {
        let is_node = |line: &str| !line.split(' ').next().unwrap_or_default().contains('.');
        lines.dedup_by(|line, before| line == before && is_node(line));
    }
    lines
}

/// The answer in our words, and with numbers that are written the same way if they have the same value.
fn by_value(answer: &Value) -> Value {
    fn numbers(value: &mut Value) {
        match value {
            Value::Object(fields) => fields.values_mut().for_each(numbers),
            Value::Array(items) => items.iter_mut().for_each(numbers),
            Value::Number(number) => *number = plain(&number.to_string()).parse().expect("it is still a number"),
            _ => {}
        }
    }
    let mut answer = in_our_words(answer);
    numbers(&mut answer);
    answer
}
/// `1.0E8` and `100000000.0` as `100000000`, and `1.50` as `15e-1`.
fn plain(number: &str) -> String {
    let (mantissa, exponent) = number.split_once(['e', 'E']).unwrap_or((number, "0"));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let fraction = fraction.trim_end_matches('0');
    let exponent = exponent.parse::<i32>().expect("an exponent is small") - fraction.len() as i32;
    let sign = if whole.starts_with('-') { "-" } else { "" };
    let digits = format!("{whole}{fraction}");
    match digits.trim_start_matches(['-', '0']) {
        "" => "0".to_owned(),
        digits if exponent < 0 => format!("{sign}{digits}e{exponent}"),
        digits => format!("{sign}{digits}{}", "0".repeat(exponent as usize)),
    }
}

/// Replaces what the two name differently: errors do not have the class of the failure here, and cursors and extensions
/// have the name of the product.
pub fn in_our_words(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let fields = fields
                .iter()
                .filter(|(name, _)| *name != "fullyQualifiedErrorClass")
                .map(|(name, value)| (our_name(name), in_our_words(value)));
            Value::Object(fields.collect::<Map<_, _>>())
        }
        Value::Array(items) => items.iter().map(in_our_words).collect(),
        Value::String(text) => cursor(text).unwrap_or_else(|| our_text(text)).into(),
        value => value.clone(),
    }
}
/// The text, or the same cursor of CortenQL if it is one of Viaduct.
pub(crate) fn our_cursor(text: &str) -> String {
    cursor(text).unwrap_or_else(|| text.to_owned())
}
fn cursor(text: &str) -> Option<String> {
    let bytes = BASE64_URL_SAFE_NO_PAD.decode(text).or_else(|_| BASE64_URL_SAFE.decode(text)).ok()?;
    let offset = std::str::from_utf8(&bytes).ok()?.strip_prefix("__viaduct:idx:")?;
    Some(BASE64_URL_SAFE_NO_PAD.encode(format!("__cortenql:idx:{offset}")))
}
fn our_name(text: &str) -> String {
    text.replace("VIADUCT", "CORTENQL")
        .replace("viaduct", "cortenql")
        .replace("Viaduct", "CortenQL")
        .replace("TenantUsageException", "UsageException")
}
fn our_text(text: &str) -> String {
    let is_package =
        |word: &str| word.split('.').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase()));
    // `java.lang.IllegalStateException:` and also `(java.lang.…`, but not `Book.summary`.
    let class = |word: &str| {
        let (package, class) = word.trim_end_matches(':').rsplit_once('.')?;
        let is_class =
            is_package(package.trim_start_matches('(')) && class.starts_with(|c: char| c.is_ascii_uppercase());
        is_class.then(|| class.to_owned())
    };
    let word = |word: &str| {
        let bracket = if word.starts_with('(') { "(" } else { "" };
        match class(word) {
            // Only the name before a message.
            Some(_) if word.ends_with(':') => bracket.to_owned(),
            Some(class) => format!("{bracket}{class} "),
            None => format!("{word} "),
        }
    };
    our_name(text.split(' ').map(word).collect::<String>().trim_end_matches(' '))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether the error of CortenQL is a known difference, if Viaduct has none.
    fn is_known(variables: Value, error: &str) -> bool {
        let request = json!({ "query": "query($v: String) { f(v: $v) }", "variables": variables });
        let answer = json!({ "response": { "data": { "f": null }, "errors": [{ "message": error, "path": ["f"] }] } });
        let expected = json!({ "response": { "data": { "f": 1 } } });
        matches!(compare(&request, &expected, &answer), Verdict::Known(_))
    }

    #[test]
    fn an_error_is_only_a_known_difference_if_the_request_has_the_mistake() {
        // The ID is `Author:a1`.
        let id = |types| format!("Invalid GlobalID: \"QXV0aG9yOmEx\" is an ID of the type {types}");
        assert!(is_known(json!({}), &id("Author and not of Book")));
        assert!(!is_known(json!({}), &id("Author and not of Author")));
        assert!(!is_known(json!({}), &id("Book and not of Author")));

        let converted = "Variable 'v' has an invalid value: Expected a string, but it was a number";
        assert!(is_known(json!({ "v": 1 }), converted));
        assert!(!is_known(json!({ "v": "1" }), converted));

        let null = "Argument 'v' has coerced Null value for NonNull type 'String!'";
        assert!(is_known(json!({ "v": null }), null));
        assert!(is_known(json!({}), null));
        assert!(!is_known(json!({ "v": "a" }), null));
    }
}
