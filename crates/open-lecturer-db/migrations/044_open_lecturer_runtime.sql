-- Rename runtime metadata while preserving stable agent/conversation ids.
-- Older migrations stay byte-for-byte intact for SQLx checksum validation.

UPDATE agent_metadata
SET agent_type = 'open-lecturer',
    name = CASE WHEN agent_source = 'internal' THEN 'Open Lecturer Agent' ELSE name END,
    icon = CASE WHEN icon = '/api/assets/logos/brand/aion.svg'
                THEN '/api/assets/logos/brand/open-lecturer.svg' ELSE icon END,
    native_skills_dirs = replace(native_skills_dirs, '.aionrs/', '.lecturer/')
WHERE agent_type = 'aionrs';

UPDATE conversations SET type = 'open-lecturer' WHERE type = 'aionrs';
UPDATE conversations SET source = 'openlecturer' WHERE source = 'aionui';
UPDATE assistant_sessions SET agent_type = 'open-lecturer' WHERE agent_type = 'aionrs';

-- Some old assistant records use a runtime label instead of the stable id.
UPDATE assistant_definitions SET agent_id = '632f31d2' WHERE agent_id = 'aionrs';
UPDATE conversation_assistant_snapshots SET agent_id = '632f31d2' WHERE agent_id = 'aionrs';

-- These JSON columns store routing metadata, not conversation message bodies.
UPDATE conversations
SET extra = replace(extra, '"aionrs"', '"open-lecturer"')
WHERE json_valid(extra) AND instr(extra, '"aionrs"') > 0;

UPDATE client_preferences
SET value = replace(value, '"aionrs"', '"open-lecturer"')
WHERE instr(value, '"aionrs"') > 0;
