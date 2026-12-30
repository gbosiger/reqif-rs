-- Project adapter for the pinned Eclipse S-Core metamodel. The CLI supplies the
-- policy JSON as data and a snapshot of the current, validated ReqIF document.
local function config(ok, message)
    if not ok then
        error("S-Core policy configuration: " .. message, 0)
    end
end

local function keys(value, at)
    config(type(value) == "table" and getmetatable(value) == nil, at .. " must be an object")
    local names = {}
    for name in pairs(value) do
        config(type(name) == "string" and name ~= "", at .. " must contain named fields")
        names[#names + 1] = name
    end
    table.sort(names)
    return names
end

local function fields(value, at, allowed)
    for _, name in ipairs(keys(value, at)) do
        config(allowed[name], at .. ": unsupported field " .. name)
    end
end

local function list(value, at)
    config(type(value) == "table" and getmetatable(value) == "json-array", at .. " must be a list")
    return value
end

local function text(value, at)
    config(type(value) == "string" and value ~= "", at .. " must be a nonempty string")
    return value
end

local function names(value, at)
    local result = {}
    for _, name in ipairs(list(value, at)) do
        result[text(name, at)] = true
    end
    return result
end

local function csv(value, at)
    local result = {}
    for name in (text(value, at) .. ","):gmatch("(.-),") do
        result[#result + 1] = text(name:match("^%s*(.-)%s*$"), at)
    end
    return result
end

local function model_id(prefix, name)
    return prefix .. name:gsub("_", "-"):upper()
end

local function model_kind(id, kind)
    local node = reqif.find(id)
    config(node and node.kind == kind, "missing " .. kind .. " " .. id)
end

local regexes = {}
local function pattern_matcher(pattern, at)
    text(pattern, at)
    if not regexes[pattern] then
        -- The pinned Python patterns all start with ^ and use $ at most once,
        -- at the end. Python's $ also matches before a single final LF.
        local outside_any_character = pattern:gsub("%[\\s\\S%]", "")
        config(pattern:sub(1, 1) == "^" and not pattern:sub(1, -2):find("$", 1, true)
            and not pattern:find("(?", 1, true) and not outside_any_character:find("\\[^d.]"),
            at .. ": unsupported regex " .. pattern)
        local translated = [[\A(?:]] .. pattern:gsub("%$$", [[(?:\n)?\z]]) .. ")"
        local ok, matcher = pcall(reqif.regex, translated)
        config(ok, at .. ": invalid regex " .. pattern .. (ok and "" or ": " .. tostring(matcher)))
        regexes[pattern] = matcher
    end
    return regexes[pattern]
end

local function check_rule(name, need, message, target)
    reqif.report({
        severity = "error",
        rule = "s-core." .. name,
        subject = need.id,
        message = message,
        related = target and {target.id} or nil,
    })
end

local policy = reqif.data
fields(policy, "policy", {
    needs_types_base_options = true, needs_types = true, needs_extra_links = true,
    graph_checks = true, prohibited_words_checks = true,
})
local base = policy.needs_types_base_options
fields(base, "needs_types_base_options", {mandatory_options = true, optional_options = true})

-- A Sphinx-Needs link option exists even when empty. On the ReqIF side
-- absence of outgoing relations projects to that empty list.
local link_names = {links = true, parent_needs = true}
for _, link in ipairs(keys(policy.needs_extra_links, "needs_extra_links")) do
    local labels = policy.needs_extra_links[link]
    fields(labels, link, {incoming = true, outgoing = true})
    text(labels.incoming, link .. ".incoming")
    text(labels.outgoing, link .. ".outgoing")
    link_names[link] = true
end

local types, types_by_id, relation_names = {}, {}, {}
local condition_fields = {id = true, type = true, title = true, content = true}
local directives = keys(policy.needs_types, "needs_types")
config(#directives > 0, "needs_types must declare at least one type")
for _, directive in ipairs(directives) do
    local raw = policy.needs_types[directive]
    fields(raw, directive, {
        mandatory_options = true, optional_options = true, mandatory_links = true, optional_links = true,
        title = true, color = true, style = true, prefix = true, parts = true, tags = true,
    })
    for _, field in ipairs({"title", "color", "style", "prefix"}) do
        if raw[field] ~= nil then text(raw[field], directive .. "." .. field) end
    end
    local type_id = model_id("SOT-SCORE-", directive)
    model_kind(type_id, "spec-object-type")
    local parts = raw.parts
    if parts == nil then parts = 3 end
    config(parts == 2 or parts == 3, directive .. ": unsupported ID part count")
    local need_type = {
        directive = directive, parts = parts, options = {}, option_names = {}, links = {},
        tags = raw.tags == nil and {} or names(raw.tags, directive .. ".tags"),
    }
    types[directive] = need_type
    types_by_id[type_id] = need_type

    local function add_option(name, pattern, required)
        local at = directive .. "." .. name
        config(not need_type.option_names[name], at .. ": duplicate option")
        local definition
        if name ~= "id" then
            definition = model_id("AD-SCORE-", directive .. "_" .. name)
            local kind = name == "version" and "attribute-definition-integer" or "attribute-definition-string"
            model_kind(definition, kind)
        end
        local rule = {
            name = name, definition = definition, required = required,
            pattern = pattern, matches = pattern_matcher(pattern, at),
        }
        need_type.options[#need_type.options + 1] = rule
        need_type.option_names[name] = rule
        condition_fields[name] = true
    end

    for _, section in ipairs({"mandatory_options", "optional_options"}) do
        config(raw[section] ~= nil and base[section] ~= nil, directive .. ": missing " .. section)
        for _, options in ipairs({base[section], raw[section]}) do
            for _, name in ipairs(keys(options, directive .. "." .. section)) do
                add_option(name, options[name], section == "mandatory_options")
            end
        end
    end
    if not need_type.option_names.id then
        local prefix = raw.prefix == nil and directive .. "__" or text(raw.prefix, directive .. ".prefix")
        config(prefix:match("^[%w_]+$"), directive .. ": unsupported inferred ID prefix")
        add_option("id", "^" .. prefix .. "[0-9a-z_]+$", true)
    end
end

for _, directive in ipairs(directives) do
    local raw, need_type = policy.needs_types[directive], types[directive]
    local seen = {}
    for _, section in ipairs({"mandatory_links", "optional_links"}) do
        for _, link in ipairs(keys(raw[section], directive .. "." .. section)) do
            local at = directive .. "." .. link
            config(link_names[link], at .. ": undeclared link")
            config(not seen[link] and not need_type.option_names[link], at .. ": duplicate link")
            seen[link] = true
            local type_id = model_id("SRT-SCORE-", link)
            model_kind(type_id, "spec-relation-type")
            relation_names[type_id] = link
            local allowed = raw[section][link]
            local targets = allowed == "ANY" and directives or csv(allowed, at)
            local matchers = {}
            for _, name in ipairs(targets) do
                config(types[name], at .. ": unknown target type " .. name)
                matchers[#matchers + 1] = types[name].option_names.id.matches
            end
            need_type.links[#need_type.links + 1] = {
                name = link, required = section == "mandatory_links", allowed = allowed, matchers = matchers,
            }
        end
    end
end

local function compile_condition(condition, at)
    if type(condition) == "string" then
        local field, operator, expected = condition:match("^([^ ]+) ([^ ]+) ([^ ]+)$")
        config(operator == "==" or operator == "!=" or operator == "contains",
            at .. ": unsupported predicate " .. condition)
        config(condition_fields[field] or link_names[field], at .. ": unknown predicate field " .. field)
        return function(need, rule)
            local value = need[field]
            if value == nil then
                check_rule(rule, need, "attribute not defined: " .. field)
                return false
            elseif operator == "==" then
                return value == expected
            elseif operator == "!=" then
                -- Upstream compares with a string, including the literal "[]".
                return value ~= expected
            end
            return type(value) == "string" and value:find(expected, 1, true) ~= nil
        end
    end

    local operators = keys(condition, at)
    local operator = operators[1]
    config(#operators == 1 and (operator == "and" or operator == "or"), at .. ": unsupported predicate")
    local operands = list(condition[operator], at)
    config(#operands >= 2, at .. ": " .. operator .. " needs at least two operands")
    local checks = {}
    for i, operand in ipairs(operands) do
        checks[i] = compile_condition(operand, at)
    end
    return function(need, rule)
        local result = operator == "and"
        for _, check in ipairs(checks) do
            -- Evaluate every operand so missing fields get their own diagnostics.
            local matched = check(need, rule)
            if operator == "and" then result = result and matched
            else result = result or matched end
        end
        return result
    end
end

local graph_checks = {}
for _, name in ipairs(keys(policy.graph_checks, "graph_checks")) do
    local rule = policy.graph_checks[name]
    local at = "graph_checks." .. name
    fields(rule, at, {needs = true, check = true, explanation = true})
    fields(rule.needs, at .. ".needs", {include = true, condition = true})
    local included = {}
    for _, directive in ipairs(csv(rule.needs.include, at .. ".needs.include")) do
        config(types[directive], at .. ": unknown subject type " .. directive)
        included[directive] = true
    end
    local selected = compile_condition(rule.needs.condition, at .. ".needs.condition")
    local explanation = text(rule.explanation, at .. ".explanation")
    local checked_links = keys(rule.check, at .. ".check")
    config(#checked_links > 0, at .. ": no endpoint checks")
    for _, link in ipairs(checked_links) do
        config(link_names[link], at .. ": undeclared link " .. link)
        local type_id = model_id("SRT-SCORE-", link)
        model_kind(type_id, "spec-relation-type")
        relation_names[type_id] = link
        graph_checks[#graph_checks + 1] = {
            name = "graph." .. name, selected = selected, included = included, link = link,
            passes = compile_condition(rule.check[link], at .. ".check." .. link),
            explanation = explanation,
        }
    end
end

local wording_checks = {}
for _, name in ipairs(keys(policy.prohibited_words_checks, "prohibited_words_checks")) do
    local raw = policy.prohibited_words_checks[name]
    local at = "prohibited_words_checks." .. name
    fields(raw, at, {types = true, title = true, content = true})
    local tags = raw.types == nil and {} or names(raw.types, at .. ".types")
    config(raw.title ~= nil or raw.content ~= nil, at .. ": no wording fields")
    for _, field in ipairs({"title", "content"}) do
        if raw[field] ~= nil then
            local words = names(raw[field], at .. "." .. field)
            for word in pairs(words) do
                config(word:match("^[a-z]+$"), at .. ": unsupported wording token " .. word)
            end
            wording_checks[#wording_checks + 1] = {
                name = "wording." .. name, field = field, tags = tags, words = words,
            }
        end
    end
end

local needs, subjects = {}, {}
for _, object in ipairs(reqif.objects()) do
    local need = {id = object.id}
    needs[object.id] = need
    local need_type = types_by_id[object.type]
    if need_type then
        subjects[#subjects + 1] = need
        need.type = need_type.directive
        for _, option in ipairs(need_type.options) do
            if option.definition then need[option.name] = object.values[option.definition] end
        end
        for _, field in ipairs({"title", "content"}) do
            need[field] = object.values[model_id("AD-SCORE-", need.type .. "_" .. field)]
        end
        for link in pairs(link_names) do need[link] = {} end
    end
end
for _, relation in ipairs(reqif.relations()) do
    local link = relation_names[relation.type]
    local subject = needs[relation.source]
    if link and subject.type then
        local targets = subject[link]
        targets[#targets + 1] = relation.target
    end
end

local function matches_any(matchers, value)
    for _, matches in ipairs(matchers) do
        if matches(value) then return true end
    end
    return false
end

local function python_space(codepoint)
    return (codepoint >= 0x09 and codepoint <= 0x0d)
        or (codepoint >= 0x1c and codepoint <= 0x20)
        or (codepoint >= 0x2000 and codepoint <= 0x200a)
        or codepoint == 0x85 or codepoint == 0xa0 or codepoint == 0x1680
        or codepoint == 0x2028 or codepoint == 0x2029 or codepoint == 0x202f
        or codepoint == 0x205f or codepoint == 0x3000
end

local function check_words(rule, need)
    local value = need[rule.field]
    if type(value) ~= "string" or value == "" then return end
    local function check(token)
        -- The Kelvin sign is the only non-ASCII character whose lowercase
        -- form is ASCII; the configured forbidden words are lowercase ASCII.
        local word = token:gsub("^%p+", ""):gsub("%p+$", ""):gsub("K", "k"):lower()
        if rule.words[word] then
            check_rule(rule.name, need, "weak word `" .. word .. "` in " .. rule.field)
        end
    end
    local start = 1
    for offset, codepoint in utf8.codes(value) do
        if python_space(codepoint) then
            check(value:sub(start, offset - 1))
            start = offset + #utf8.char(codepoint)
        end
    end
    check(value:sub(start))
end

for _, need in ipairs(subjects) do
    local need_type = types[need.type]
    local _, separators = need.id:gsub("__", "")
    if separators + 1 ~= need_type.parts then
        check_rule("id-parts", need, "expected " .. need_type.parts .. " ID parts separated by `__`")
    end
    for _, rule in ipairs(need_type.options) do
        local value = need[rule.name]
        -- S-Core treats falsey scalars, including integer version 0, as missing.
        if value == nil or value == "" or value == 0 then
            if rule.required then
                check_rule("option." .. rule.name, need, "missing required attribute `" .. rule.name .. "`")
            end
        elseif not rule.matches(tostring(value)) then
            check_rule("option." .. rule.name, need,
                rule.name .. " (" .. tostring(value) .. ") does not follow pattern `" .. rule.pattern .. "`")
        end
    end
    for _, rule in ipairs(need_type.links) do
        if rule.required and #need[rule.name] == 0 then
            check_rule("link." .. rule.name, need, "missing required link `" .. rule.name .. "`")
        end
        for _, target in ipairs(need[rule.name]) do
            if not matches_any(rule.matchers, target) then
                check_rule("link." .. rule.name, need,
                    "linked ID `" .. target .. "` does not match allowed ID patterns for " .. rule.allowed,
                    needs[target])
            end
        end
    end
    for _, rule in ipairs(wording_checks) do
        local selected = next(rule.tags) == nil
        for tag in pairs(rule.tags) do selected = selected or need_type.tags[tag] end
        if selected then check_words(rule, need) end
    end
    for _, rule in ipairs(graph_checks) do
        if rule.included[need.type] and rule.selected(need, rule.name) then
            for _, target_id in ipairs(need[rule.link]) do
                local target = needs[target_id]
                if not rule.passes(target, rule.name) then
                    check_rule(rule.name, need, "linked ID `" .. target_id .. "` fails `" ..
                        rule.link .. "` condition. " .. rule.explanation, target)
                end
            end
        end
    end
end
