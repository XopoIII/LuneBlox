--!strict
local net = require("@lune/net")
local process = require("@lune/process")
local stdio = require("@lune/stdio")
local task = require("@lune/task")

local PORT = 8899
local AUTHORITY = `127.0.0.1:{PORT}`
local URL = `http://{AUTHORITY}`

local handle = net.serve(PORT, function(request)
	if request.path == "/redirect" then
		return {
			status = 302,
			headers = { location = "/target" },
		}
	end
	return request.headers.host or ""
end)

local thread = task.delay(1, function()
	stdio.ewrite("Host header test did not finish in time\n")
	process.exit(1)
end)

-- A non-default port must be part of the Host header
local response = net.request(URL .. "/")
assert(response.statusCode == 200, "Request should succeed")
assert(response.body == AUTHORITY, `Expected Host '{AUTHORITY}', got '{response.body}'`)

-- A caller-provided Host header must not be overwritten
local customHeaders: { [string]: string } = { Host = "example.test" }
local custom = net.request({
	url = URL .. "/",
	headers = customHeaders,
})
assert(custom.statusCode == 200, "Request with a custom Host should succeed")
assert(custom.body == "example.test", `Expected custom Host, got '{custom.body}'`)

-- A relative redirect must still send a Host header
local redirect = net.request(URL .. "/redirect")
assert(redirect.statusCode == 200, "Redirected request should succeed")
assert(
	redirect.body == AUTHORITY,
	`Expected Host '{AUTHORITY}' after redirect, got '{redirect.body}'`
)

task.cancel(thread)

handle:stop()
