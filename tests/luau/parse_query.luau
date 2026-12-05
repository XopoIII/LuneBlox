--!strict
local luau = require("@lune/luau")

local source = "local a = 1\nlocal b = 2\nprint(a, b)\n"
local ast = luau.parse(source)

local calls = ast:findAll(function(node)
	return node.kind == "FunctionCall"
end)
assert(#calls == 1, "expected one call")
assert(calls[1].name == "print", "expected source order to keep the call")

local every_node = ast:findAll(function()
	return true
end)
assert(#every_node > 1, "expected every node")

local ok, message = pcall(function()
	ast:findAll(function()
		error("predicate boom")
	end)
end)
assert(ok == false, "expected a predicate error to propagate")
assert(
	string.find(tostring(message), "predicate boom", 1, true) ~= nil,
	"expected the predicate message"
)

assert(ast:nodeAt(#source + 1) == nil, "expected no node past the source")

local line_ok = pcall(function()
	ast:lineCol(#source + 1)
end)
assert(line_ok == false, "expected lineCol past the source to fail")

local method_source = "local obj = {}\nobj:Destroy()\n"
local method_ast = luau.parse(method_source)
local methods = method_ast:findAll(function(node)
	return node.kind == "MethodCall"
end)
assert(#methods == 1, "expected one method call")
assert(methods[1].name == "Destroy", "expected the method name")

local long_source = "local s = [=[-- not a comment]=]\n-- real comment\n"
local long_ast = luau.parse(long_source, { includeComments = true })
local comments = 0
for _, token in long_ast:tokens() do
	if token.kind == "comment" then
		comments += 1
	end
end
assert(comments == 1, "expected only the real comment")

local crlf_source = "local x = 1\r\nprint(x)\r\n"
local crlf_ast = luau.parse(crlf_source)
local crlf_calls = crlf_ast:findAll(function(node)
	return node.kind == "FunctionCall"
end)
assert(#crlf_calls == 1, "expected a call with CRLF")
assert(crlf_calls[1].line == 2, "expected CRLF to count as one line")
assert(crlf_calls[1]:text() == "print(x)", "expected CRLF call text")

local nested_source = "print(string.format('%s', tostring(1)))\n"
local nested_ast = luau.parse(nested_source)
local nested_calls = nested_ast:findAll(function(node)
	return node.kind == "FunctionCall"
end)
assert(#nested_calls == 3, "expected nested calls")
assert(nested_calls[1].name == "print", "expected the outer call first")
assert(nested_calls[3].name == "tostring", "expected the inner call last")
