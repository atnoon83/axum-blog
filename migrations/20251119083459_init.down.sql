-- Drop triggers
DROP TRIGGER IF EXISTS trg_blog_normalize_tags ON blog;
DROP TRIGGER IF EXISTS set_blog_updated_at ON blog;
DROP TRIGGER IF EXISTS set_comment_updated_at ON comment;
DROP TRIGGER IF EXISTS set_user_updated_at ON user;

-- Drop indexes
DROP INDEX IF EXISTS idx_comment_parent_id;
DROP INDEX IF EXISTS idx_comment_blog_id;
DROP INDEX IF EXISTS idx_blog_tags;
DROP INDEX IF EXISTS idx_blog_published_at;
DROP INDEX IF EXISTS idx_blog_published;
DROP INDEX IF EXISTS idx_refresh_token;

-- Drop tables
DROP TABLE IF EXISTS comment;
DROP TABLE IF EXISTS user;
DROP TABLE IF EXISTS blog;
DROP TABLE IF EXISTS refresh_token;

-- Drop functions
DROP FUNCTION IF EXISTS normalize_blog_tags();
DROP FUNCTION IF EXISTS set_updated_at_timestamp();
