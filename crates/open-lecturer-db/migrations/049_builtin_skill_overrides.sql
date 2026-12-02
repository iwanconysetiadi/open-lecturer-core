-- Distinguish a user-selected skill default from a snapshot copied while
-- changing another setting (for example the model).
ALTER TABLE assistant_definitions
ADD COLUMN builtin_skills_overridden INTEGER NOT NULL DEFAULT 0;

-- Preserve identifiable selections made before the marker existed. Legacy
-- empty fixed lists have no selection history and inherit the shipped defaults.
UPDATE assistant_definitions AS d
SET builtin_skills_overridden = 1
WHERE d.source = 'builtin'
  AND d.user_id IS NOT NULL
  AND (
      d.default_skills_mode = 'auto'
      OR EXISTS (
          SELECT 1 FROM assistant_preferences p
          WHERE p.user_id = d.user_id
            AND p.assistant_definition_id = d.id
            AND json_array_length(p.last_skill_ids) > 0
      )
  );
