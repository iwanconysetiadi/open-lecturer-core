-- Retire only the former global builtin entry; user-imported skills stay intact.
UPDATE skills
SET enabled = 0,
    deleted_at = CAST(strftime('%s', 'now') AS INTEGER) * 1000,
    updated_at = CAST(strftime('%s', 'now') AS INTEGER) * 1000
WHERE name = 'weixin-file-send'
  AND source = 'builtin'
  AND user_id IS NULL
  AND deleted_at IS NULL;
