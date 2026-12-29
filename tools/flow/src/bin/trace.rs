//! Runs a program and writes each line of this repository that it runs between `flow_begin` and `flow_end`.
//!
//! `trace <folder of the repository> <file for the lines> <program> [argument]`
//!
//! It works like a debugger: the debug information says at which address each line starts, and a breakpoint stops the
//! program at all of them. So nothing has to be added to the code of the framework. Only for Linux on x86-64.
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() {
    panic!("the tracer only runs on Linux with an x86-64 processor");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let [root, out, command @ ..] = &arguments[..] else { panic!("usage: trace <root> <out> <program> [argument]") };
    let program = std::fs::read(&command[0])?;
    let places = tracer::Places::read(&program, root)?;
    let hits = tracer::run(command, &places)?;
    let lines: String = hits
        .iter()
        .map(|address| (address, places.lines[address]))
        .map(|(address, (file, line))| format!("{}:{line} {address}\n", places.files[file]))
        .collect();
    std::fs::write(out, lines)?;
    Ok(())
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod tracer {
    use std::collections::HashMap;
    use std::error::Error;
    use std::ffi::CString;
    use std::fs::{File, OpenOptions};
    use std::os::unix::fs::FileExt;
    use std::path::{Path, PathBuf};

    use gimli::{DwarfSections, EndianSlice, LittleEndian};
    use object::{Object, ObjectSection, ObjectSymbol};

    /// The instruction that stops a program for its debugger.
    const BREAKPOINT: u8 = 0xcc;

    /// A line of the source, as the index of its file and its number.
    type Line = (usize, u64);

    /// Where the lines are in a program.
    pub struct Places {
        pub files: Vec<String>,
        pub lines: HashMap<u64, Line>,
        begin: u64,
        end: u64,
        /// Whether the addresses are relative to where the program is loaded.
        is_relative: bool,
    }
    impl Places {
        /// Reads the debug information of a program, and keeps the lines of files below `root`.
        pub fn read(program: &[u8], root: &str) -> Result<Self, Box<dyn Error>> {
            let program = object::File::parse(program)?;
            let address_of = |name| {
                let symbol = program.symbols().find(|symbol| symbol.name() == Ok(name));
                symbol.map(|symbol| symbol.address()).ok_or(format!("the program has no {name}"))
            };
            let (begin, end) = (address_of("flow_begin")?, address_of("flow_end")?);
            let sections = DwarfSections::load(|id| -> Result<_, object::Error> {
                program.section_by_name(id.name()).map_or(Ok(Default::default()), |section| section.uncompressed_data())
            })?;
            let dwarf = sections.borrow(|section| EndianSlice::new(section, LittleEndian));
            let code = program.section_by_name(".text").ok_or("the program has no code")?;
            let code = code.address()..code.address() + code.size();

            let (mut files, mut lines) = (vec![], HashMap::new());
            let mut units = dwarf.units();
            while let Some(header) = units.next()? {
                let unit = dwarf.unit(header)?;
                let Some(line_program) = unit.line_program.clone() else { continue };
                let folder = unit.comp_dir.map(|folder| folder.to_string_lossy().into_owned()).unwrap_or_default();
                let mut known: HashMap<u64, Option<usize>> = HashMap::new();
                let mut rows = line_program.rows();
                while let Some((header, row)) = rows.next_row()? {
                    // The last row of a function has the address behind it, where the next one can begin.
                    let is_line = row.is_stmt() && !row.end_sequence() && code.contains(&row.address());
                    let Some(line) = row.line().filter(|_| is_line) else { continue };
                    let file = *known.entry(row.file_index()).or_insert_with(|| {
                        let file = row.file(header)?;
                        let text = |value| Some(dwarf.attr_string(&unit, value).ok()?.to_string_lossy().into_owned());
                        let path = PathBuf::from(&folder).join(text(file.directory(header)?)?);
                        let name = own_file(&path.join(text(file.path_name())?), root)?;
                        Some(files.iter().position(|file| *file == name).unwrap_or_else(|| {
                            files.push(name);
                            files.len() - 1
                        }))
                    });
                    if let Some(file) = file {
                        lines.entry(row.address()).or_insert((file, line.get()));
                    }
                }
            }
            let is_relative = program.kind() == object::ObjectKind::Dynamic;
            Ok(Self { files, lines, begin, end, is_relative })
        }
    }

    /// The path below `root`, for the sources of the framework and of the recorded app.
    fn own_file(path: &Path, root: &str) -> Option<String> {
        let path = std::fs::canonicalize(path).ok()?;
        let path = path.strip_prefix(root).ok()?.to_str()?;
        (path.starts_with("crates/") || path == "tools/flow/src/lib.rs").then(|| path.to_owned())
    }

    /// Runs the command, and gives the lines in the order in which they ran.
    pub fn run(command: &[String], places: &Places) -> Result<Vec<u64>, Box<dyn Error>> {
        let arguments =
            command.iter().map(|argument| CString::new(argument.as_str())).collect::<Result<Vec<_>, _>>()?;
        let mut pointers: Vec<_> = arguments.iter().map(|argument| argument.as_ptr()).collect();
        pointers.push(std::ptr::null());
        // SAFETY: the child only calls what is allowed between `fork` and `execv`.
        let child = unsafe {
            let child = libc::fork();
            if child == 0 {
                // The same addresses each time, since some maps have them as keys.
                libc::personality(libc::ADDR_NO_RANDOMIZE as libc::c_ulong);
                libc::ptrace(libc::PTRACE_TRACEME, 0, 0, 0);
                libc::execv(pointers[0], pointers.as_ptr());
                libc::_exit(127);
            }
            child
        };
        // The child stops when the program is loaded.
        wait(child);
        // SAFETY: the child is stopped, here and below. Threads that it starts are followed too.
        unsafe { libc::ptrace(libc::PTRACE_SETOPTIONS, child, 0, libc::PTRACE_O_TRACECLONE | libc::PTRACE_O_EXITKILL) };
        let memory = OpenOptions::new().read(true).write(true).open(format!("/proc/{child}/mem"))?;
        let start = if places.is_relative { start_of(child, &command[0])? } else { 0 };
        let (begin, end) = (start + places.begin, start + places.end);
        let first = set_breakpoint(&memory, begin)?;

        let mut replaced = HashMap::new();
        let mut hits = vec![];
        let mut thread = child;
        loop {
            unsafe { libc::ptrace(libc::PTRACE_CONT, thread, 0, 0) };
            let mut status;
            (thread, status) = wait(-1);
            // The end of another thread.
            while thread != child && !libc::WIFSTOPPED(status) {
                (thread, status) = wait(-1);
            }
            if libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0 {
                return Ok(hits);
            }
            // A new thread, seen by the one that starts it and by itself.
            let is_new_thread = status >> 16 == libc::PTRACE_EVENT_CLONE || libc::WSTOPSIG(status) == libc::SIGSTOP;
            if libc::WIFSTOPPED(status) && is_new_thread {
                continue;
            }
            if !libc::WIFSTOPPED(status) || libc::WSTOPSIG(status) != libc::SIGTRAP {
                return Err(format!("the program failed with status {status:#x}").into());
            }
            let mut registers: libc::user_regs_struct = unsafe { std::mem::zeroed() };
            unsafe { libc::ptrace(libc::PTRACE_GETREGS, thread, 0, &mut registers) };
            // The processor is already behind the breakpoint.
            registers.rip -= 1;
            let address = registers.rip;
            unsafe { libc::ptrace(libc::PTRACE_SETREGS, thread, 0, &registers) };
            if address == begin {
                memory.write_all_at(&[first], begin)?;
                for address in places.lines.keys().map(|address| start + address).chain([end]) {
                    replaced.insert(address, set_breakpoint(&memory, address)?);
                }
            } else if address == end {
                for (address, byte) in &replaced {
                    memory.write_all_at(&[*byte], *address)?;
                }
            } else {
                hits.push(address - start);
                // Runs the instruction that was there, and sets the breakpoint again.
                memory.write_all_at(&[replaced[&address]], address)?;
                unsafe { libc::ptrace(libc::PTRACE_SINGLESTEP, thread, 0, 0) };
                wait(thread);
                memory.write_all_at(&[BREAKPOINT], address)?;
            }
        }
    }

    /// Waits until a thread stops or ends, or any of them for -1. Gives which one it was, and why.
    fn wait(thread: libc::pid_t) -> (libc::pid_t, libc::c_int) {
        let mut status = 0;
        // SAFETY: `status` lives longer than the call.
        let thread = unsafe { libc::waitpid(thread, &mut status, libc::__WALL) };
        (thread, status)
    }

    /// Gives the byte that was there.
    fn set_breakpoint(memory: &File, address: u64) -> std::io::Result<u8> {
        let mut byte = [0];
        memory.read_exact_at(&mut byte, address)?;
        memory.write_all_at(&[BREAKPOINT], address)?;
        Ok(byte[0])
    }

    /// Where the program is loaded.
    fn start_of(child: libc::pid_t, program: &str) -> Result<u64, Box<dyn Error>> {
        let program = std::fs::canonicalize(program)?;
        let maps = std::fs::read_to_string(format!("/proc/{child}/maps"))?;
        let first = maps.lines().find(|line| program.to_str().is_some_and(|program| line.ends_with(program)));
        let address = first.and_then(|line| line.split('-').next()).ok_or("the program is not loaded")?;
        Ok(u64::from_str_radix(address, 16)?)
    }
}
