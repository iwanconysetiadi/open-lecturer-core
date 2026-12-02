-- Change only the bundled engine's default display name; keep its routing ID,
-- runtime type, bindings and user-authored names intact.
UPDATE agent_metadata
SET name = 'Cony'
WHERE agent_type = 'open-lecturer'
  AND agent_source = 'internal'
  AND name = 'Open Lecturer Agent';
