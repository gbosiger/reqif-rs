local requirements = reqif.objects("SOT-REQUIREMENT")
local relations = reqif.relations("SRT-VERIFIES")

print(string.format("requirements: %d", #requirements))
print(string.format("verification relations: %d", #relations))
