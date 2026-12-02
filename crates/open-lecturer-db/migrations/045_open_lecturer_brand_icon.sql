-- Use a distinct color icon URL so clients stop using the cached legacy SVG.
UPDATE agent_metadata
SET icon = '/api/assets/logos/brand/open-lecturer.png'
WHERE agent_type = 'open-lecturer'
  AND icon IN (
    '/api/assets/logos/brand/open-lecturer.svg',
    '/api/assets/logos/brand/aion.svg'
  );
