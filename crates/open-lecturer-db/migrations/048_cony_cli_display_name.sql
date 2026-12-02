-- Give the built-in CLI engine a clear display name while preserving its
-- stable runtime identity and any user-customized name.
UPDATE agent_metadata
SET name = 'Cony CLI'
WHERE agent_type = 'open-lecturer'
  AND agent_source = 'internal'
  AND name IN ('Open Lecturer Agent', 'Cony');
