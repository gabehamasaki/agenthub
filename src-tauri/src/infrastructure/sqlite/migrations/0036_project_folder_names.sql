-- Projects added on Windows were named after the whole path ("D:\Game" kept only "D:").
-- Rename those to the last folder of the saved path.
UPDATE projects
SET name = replace(
    rtrim(replace(path, '\', '/'), '/'),
    rtrim(rtrim(replace(path, '\', '/'), '/'), replace(rtrim(replace(path, '\', '/'), '/'), '/', '')),
    ''
)
WHERE (name LIKE '%:%' OR name LIKE '%\%' OR name LIKE '%/%')
  AND replace(rtrim(replace(path, '\', '/'), '/'), rtrim(rtrim(replace(path, '\', '/'), '/'), replace(rtrim(replace(path, '\', '/'), '/'), '/', '')), '') <> '';
