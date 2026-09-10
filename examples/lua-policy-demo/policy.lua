for _, requirement in ipairs(reqif.objects("SOT-REQUIREMENT")) do
    if reqif.value(requirement, "AD-STATUS") ~= "valid" then
        reqif.report({
            severity = "error",
            rule = "requirement.valid-status",
            subject = requirement.id,
            message = "requirements must have status valid",
        })
    end

    if #reqif.incoming(requirement.id, "SRT-VERIFIES") == 0 then
        reqif.report({
            severity = "error",
            rule = "requirement.verification",
            subject = requirement.id,
            message = "requirements must have verification evidence",
        })
    end
end
