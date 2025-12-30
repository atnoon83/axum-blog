-- Drop triggers
DROP TRIGGER IF EXISTS trg_blog_normalize_tags ON blogs;
DROP TRIGGER IF EXISTS set_blog_updated_at ON blogs;
DROP TRIGGER IF EXISTS set_comment_updated_at ON comments;
DROP TRIGGER IF EXISTS set_user_updated_at ON users;

-- Drop indexes
DROP INDEX IF EXISTS idx_comments_parent_id;
DROP INDEX IF EXISTS idx_comments_blog_id;
DROP INDEX IF EXISTS idx_blogs_tags;
DROP INDEX IF EXISTS idx_blogs_published_at;
DROP INDEX IF EXISTS idx_blogs_published;

-- Drop tables
DROP TABLE IF EXISTS comments;
DROP TABLE IF EXISTS users;
DROP TABLE IF EXISTS blogs;

-- Drop functions
DROP FUNCTION IF EXISTS normalize_blog_tags();
DROP FUNCTION IF EXISTS set_updated_at_timestamp();
