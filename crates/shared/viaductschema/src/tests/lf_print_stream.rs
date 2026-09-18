// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/cli/LfPrintStream.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 7
pub struct LfPrintStream {
    pub out: OutputStream,
}

impl LfPrintStream {
    pub fn new(out: OutputStream) -> Self {
        Self { out }
    }

    pub fn println(&self) -> Inferred { write('\n'.code) }

    pub fn println(&self, x: Option<String>) {
        print(x);
        write('\n'.code);
    }
}

// Kotlin line 18
pub fn append_line_lf(receiver: StringBuilder, s: CharSequence) -> StringBuilder { append(s).append('\n') }
