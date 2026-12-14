--!strict
local roblox = require("@lune/roblox")
local Instance = roblox.Instance

local root = Instance.new("Model")
local child = Instance.new("Part")
local objValue1 = Instance.new("ObjectValue")
local objValue2 = Instance.new("ObjectValue")

objValue1.Name = "ObjectValue1"
objValue2.Name = "ObjectValue2"
(objValue1 :: any).Value = root;
(objValue2 :: any).Value = child
objValue1.Parent = child
objValue2.Parent = child
child.Parent = root

local clonedChild = child:Clone()
assert(clonedChild ~= child)
assert(clonedChild.Parent == nil)

-- Indexing by name goes through the metatable, which the solver cannot see
local clonedObjValue1 = (clonedChild :: any)[objValue1.Name]
local clonedObjValue2 = (clonedChild :: any)[objValue2.Name]

assert(clonedObjValue1 ~= objValue1)
assert(clonedObjValue2 ~= objValue2)

assert(clonedObjValue1.Value == root, "ObjectValue1.Value should still point to original root")
assert(clonedObjValue2.Value == clonedChild, "ObjectValue2.Value should point to cloned child")
