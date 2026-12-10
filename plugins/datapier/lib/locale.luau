-- 旧宿主读取与 tern.i18n 相同的目录；工作台绑定后优先使用工作台语言。
local M = {}
local catalogs = {}
for _, tag in ipairs({ "en", "zh-CN" }) do
  local ok, value = pcall(function()
    return tern.json.decode(tern.fs.read(tern.plugin.dir .. "/locales/" .. tag .. ".json", 512 * 1024))
  end)
  catalogs[tag] = if ok and type(value) == "table" then value else {}
end
local observed = nil
local current = nil
local changed = nil

local function effective()
  if observed ~= nil then
    return if observed then "en" else "zh-CN"
  end
  if tern.i18n and tern.i18n.locale then
    local ok, tag = pcall(tern.i18n.locale)
    if ok and type(tag) == "string" then
      local normalized = tag:lower():gsub("_", "-")
      if normalized == "zh" or normalized == "zh-cn" or normalized == "zh-hans" or normalized:match("^zh%-hans%-") then
        return "zh-CN"
      end
    end
  end
  return "en"
end

function M.refresh()
  local next_locale = effective()
  if current ~= next_locale then
    current = next_locale
    if changed then
      changed()
    end
  end
end

function M.observe(english)
  observed = english
  M.refresh()
end

function M.on_change(callback)
  changed = callback
  current = effective()
end

function M.text(key, english)
  local tag = if english == nil then effective() else (if english then "en" else "zh-CN")
  local fallback = catalogs.en[key] or key
  if tern.i18n and tern.i18n.t then
    local ok, value = pcall(tern.i18n.t, key, { locale = tag, default = fallback })
    if ok and type(value) == "string" then
      return value
    end
  end
  return catalogs[tag][key] or fallback
end

return M
