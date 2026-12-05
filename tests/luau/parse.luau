--!strict
local luau = require("@lune/luau")

assert(type(luau.parse) == "function", "expected `luau.parse` to be a function")
assert(luau.astVersion == 1, "expected AST version 1")

local source = "local x = 1\nprint(x)\n"
local ast = luau.parse(source)
local root = ast:root()

assert(root.kind == "Chunk", "expected the root to be a Chunk")
assert(root.span.start == 0, "expected the root to start at byte 0")
assert(root.span.finish == #source, "expected the root to cover the source")
assert(root:text() == source, "expected the root text to be the source")

local tokens = ast:tokens()
assert(#tokens > 0, "expected tokens")

local found_print = false
for _, token in tokens do
	if token.kind == "name" and token.text == "print" then
		found_print = true
	end
end
assert(found_print, "expected a `print` name token")

local calls = ast:findAll(function(node)
	return node.kind == "FunctionCall"
end)
assert(#calls == 1, "expected one function call")

local call = calls[1]
assert(call.name == "print", "expected the call name to be print")
assert(call:text() == "print(x)", "expected the exact call text")
assert(call.line == 2, "expected the call on line 2")
assert(call.column == 1, "expected the call at column 1")

local args = call:arguments()
assert(args ~= nil, "expected call arguments")
assert(#args == 1, "expected one argument")
assert(args[1]:text() == "x", "expected the argument text")

assert(call.parent ~= nil, "expected the call to have a parent")
assert(call.parent.kind ~= nil, "expected the parent to have a kind")

local line, column = ast:lineCol(call.span.start)
assert(line == 2 and column == 1, "expected lineCol to point at the call")
assert(ast:offset(2, 1) == call.span.start, "expected offset to invert lineCol")

local at = ast:nodeAt(call.span.start)
assert(at ~= nil, "expected a node at the call offset")
assert(
	at.span.start <= call.span.start and call.span.start <= at.span.finish,
	"expected a containing node"
)

local without_comments = luau.parse("-- hello\nprint(1)\n")
for _, token in without_comments:tokens() do
	assert(token.kind ~= "comment", "expected comments to be excluded by default")
end

local with_comments = luau.parse("-- hello\nprint(1)\n", { includeComments = true })
local found_comment = false
for _, token in with_comments:tokens() do
	if token.kind == "comment" and token.text == "-- hello" then
		found_comment = true
	end
end
assert(found_comment, "expected comments to be included")

local parsed_but_not_run = luau.parse("error('must not run')")
assert(parsed_but_not_run:root().kind == "Chunk", "expected parsing without execution")
