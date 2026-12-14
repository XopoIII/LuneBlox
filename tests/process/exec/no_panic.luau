--!strict
local process = require("@lune/process")

-- Executing a non existent command as a child process
-- should not panic, but should error

local success = pcall(function()
	process.exec("someProgramThatDoesNotExist")
end)
assert(not success, "Spawned a non-existent program")
