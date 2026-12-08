/*!
    Constants for working with Luau module paths.
*/

/// Prefix marking a chunk name as a file path.
pub const FILE_CHUNK_PREFIX: char = '@';
/// Base name of a directory module's entry file, `init.luau`.
pub const FILE_NAME_INIT: &str = "init";
/// Name of the Luau configuration file.
pub const FILE_NAME_CONFIG: &str = ".luaurc";
/// File extensions tried when resolving a module.
pub const FILE_EXTENSIONS: [&str; 2] = ["luau", "lua"];
