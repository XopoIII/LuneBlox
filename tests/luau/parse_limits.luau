--!strict
local luau = require("@lune/luau")

local ok, message = pcall(function()
	luau.parse("local = = =")
end)
assert(ok == false, "expected invalid source to fail")
assert(#tostring(message) > 0, "expected a parse error message")

local deep_source = string.rep("(", 300) .. "1" .. string.rep(")", 300)
local deep_ok = pcall(function()
	luau.parse(deep_source, { maxDepth = 32 })
end)
assert(deep_ok == false, "expected maxDepth to reject deep nesting")

local nodes_ok = pcall(function()
	luau.parse("local a = 1\nlocal b = 2\n", { maxNodes = 1 })
end)
assert(nodes_ok == false, "expected maxNodes to reject a larger tree")

local parsed_but_not_run = luau.parse("error('must not run')")
assert(parsed_but_not_run:root().kind == "Chunk", "expected parsing without execution")

local lines = {}
for index = 1, 500 do
	lines[index] = `local value{index} = {index}`
end
local large = table.concat(lines, "\n")
local large_ast = luau.parse(large)
assert(large_ast:root().span.finish == #large, "expected a 500-line file to parse")
assert(#large_ast:findAll(function(node)
	return node.kind == "LocalAssignment"
end) == 500, "expected 500 local assignments")
