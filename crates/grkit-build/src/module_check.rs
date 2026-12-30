//! The checks of module code that the link of the module file does not make:
//! the stack of the deepest chain of calls, and pointers to fixed addresses.
//!
//! They read a second compilation of each source, which the module file does
//! not use. Each function has a section of its own there and calls the others
//! with a branch, so the relocations of a section are the calls of its
//! function.

use crate::{
    arm::{object_functions, ObjectFunction},
    components::path,
    toolchain::{run, Toolchain},
};
use anyhow::{bail, ensure, Result};
use std::{collections::BTreeMap, fs, path::Path};

/// The most stack that a chain of module calls may take. Module code runs on
/// the stacks of firmware tasks. docs/module-reference.md (Code rules) gives
/// the smaller budget to plan for in a plane filter.
pub const STACK_LIMIT: u32 = 1536;

/// The deepest chain of calls of a module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stack {
    pub bytes: u32,
    /// The functions of the chain, the caller first.
    pub chain: Vec<String>,
}

/// Check the sources, which `flags` compile, and return their deepest chain.
pub fn check(
    sources: &[&Path],
    flags: &[String],
    directory: &Path,
    tools: &Toolchain,
) -> Result<Stack> {
    let mut functions = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        let object = directory.join(format!("check-{index}.o"));
        let ir = directory.join(format!("check-{index}.ll"));
        for (kind, extra, out) in [
            (
                "-c",
                &["-ffunction-sections", "-fstack-size-section"][..],
                &object,
            ),
            ("-S", &["-emit-llvm"][..], &ir),
        ] {
            let mut arguments: Vec<&str> = flags.iter().map(String::as_str).collect();
            arguments.extend(extra);
            arguments.extend([kind, path(source)?, "-o", path(out)?]);
            run(&tools.clang, arguments)?;
        }
        if let Some((function, address)) = fixed_address(&fs::read_to_string(&ir)?) {
            bail!(
                "{function} in {} uses the fixed address {address:#x}: a module runs on each camera, so it calls only the services of runtime/sdk/grkit.h",
                source.display()
            );
        }
        for function in object_functions(&fs::read(&object)?)? {
            functions.push((index, function));
        }
    }
    let stack = deepest(&functions)?;
    ensure!(
        stack.bytes <= STACK_LIMIT,
        "The calls {} take {} bytes of stack, and a module may take {STACK_LIMIT}: keep large arrays in the scratch of the PictureSet or in static data",
        stack.chain.join(" > "),
        stack.bytes
    );
    Ok(stack)
}

/// The first function of LLVM IR that makes a pointer of a constant, and the
/// constant.
fn fixed_address(ir: &str) -> Option<(String, u32)> {
    const CAST: &str = "inttoptr (i32 ";
    let mut function = "The data".to_owned();
    for line in ir.lines() {
        if line.starts_with("define ") {
            if let Some(name) = line.split('@').nth(1) {
                function = name.split('(').next().unwrap_or(name).to_owned();
            }
        } else if line == "}" {
            function = "The data".to_owned();
        }
        if let Some((_, rest)) = line.split_once(CAST) {
            let value = rest.split(' ').next()?.parse::<i64>().ok()?;
            return Some((function, value as u32));
        }
    }
    None
}

/// The deepest chain of calls. A call through a pointer, such as a timer
/// callback, starts a chain of its own.
fn deepest(functions: &[(usize, ObjectFunction)]) -> Result<Stack> {
    // A name of the same source comes first: a static function can have the
    // name of a function of another source.
    let mut by_name: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (index, (_, function)) in functions.iter().enumerate() {
        by_name.entry(&function.name).or_default().push(index);
    }
    let callees = |index: usize| -> Vec<usize> {
        let (source, function) = &functions[index];
        function
            .calls
            .iter()
            .filter_map(|name| {
                let found = by_name.get(name.as_str())?;
                found
                    .iter()
                    .find(|&&at| functions[at].0 == *source)
                    .or(found.first())
                    .copied()
            })
            .collect()
    };
    fn visit(
        index: usize,
        functions: &[(usize, ObjectFunction)],
        callees: &dyn Fn(usize) -> Vec<usize>,
        open: &mut Vec<usize>,
        done: &mut BTreeMap<usize, Stack>,
    ) -> Result<Stack> {
        if let Some(stack) = done.get(&index) {
            return Ok(stack.clone());
        }
        let name = &functions[index].1.name;
        ensure!(
            !open.contains(&index),
            "{name} calls itself, directly or through other functions: a module has no stack for recursion"
        );
        open.push(index);
        let mut best = Stack::default();
        for callee in callees(index) {
            let stack = visit(callee, functions, callees, open, done)?;
            if stack.bytes > best.bytes {
                best = stack;
            }
        }
        open.pop();
        best.bytes += functions[index].1.frame;
        best.chain.insert(0, name.clone());
        done.insert(index, best.clone());
        Ok(best)
    }
    let mut done = BTreeMap::new();
    let mut best = Stack::default();
    for index in 0..functions.len() {
        let stack = visit(index, functions, &callees, &mut Vec::new(), &mut done)?;
        if stack.bytes > best.bytes {
            best = stack;
        }
    }
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn function(name: &str, frame: u32, calls: &[&str]) -> ObjectFunction {
        ObjectFunction {
            name: name.into(),
            frame,
            calls: calls.iter().map(|&call| call.into()).collect(),
        }
    }

    #[test]
    fn the_deepest_chain_follows_the_calls_of_each_source() -> Result<()> {
        let functions = [
            (0, function("apply", 100, &["row", "divide", "step"])),
            (0, function("row", 300, &[])),
            (0, function("step", 8, &["other"])),
            // Another source has a static function of the same name.
            (1, function("row", 900, &[])),
            (1, function("other", 400, &[])),
        ];
        let stack = deepest(&functions[..3])?;
        assert_eq!(
            (stack.bytes, stack.chain.join(" ")),
            (400, "apply row".into())
        );
        assert_eq!(deepest(&functions)?.chain, ["row"]);
        let error = deepest(&[(0, function("a", 8, &["b"])), (0, function("b", 8, &["a"]))]);
        assert!(error.unwrap_err().to_string().contains("calls itself"));
        Ok(())
    }

    #[test]
    fn a_constant_pointer_names_its_function() {
        let ir = "define dso_local void @paint(ptr %0, i32 %1) #0 {\n  store volatile i32 1, ptr inttoptr (i32 1392508928 to ptr), align 4\n}\n";
        assert_eq!(fixed_address(ir), Some(("paint".into(), 0x5300_0000)));
        assert_eq!(fixed_address("  %3 = inttoptr i32 %2 to ptr\n"), None);
    }
}
