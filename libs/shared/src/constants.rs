// Pagination defaults
pub const DEFAULT_PAGE: u64 = 1;
pub const DEFAULT_PAGE_SIZE: u64 = 20;
pub const MAX_PAGE_SIZE: u64 = 100;

// Post status
pub const POST_STATUS_DRAFT: &str = "draft";
pub const POST_STATUS_PRIVATE: &str = "private";
pub const POST_STATUS_PUBLISHED: &str = "published";
pub const POST_STATUS_ARCHIVED: &str = "archived";

// User roles
pub const ROLE_SUPER_ADMIN: &str = "super_admin";
pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_EDITOR: &str = "editor";
pub const ROLE_AUTHOR: &str = "author";
pub const ROLE_USER: &str = "user";

// User status
pub const USER_STATUS_ACTIVE: &str = "active";
pub const USER_STATUS_INACTIVE: &str = "inactive";
pub const USER_STATUS_BANNED: &str = "banned";

// Comment status
pub const COMMENT_STATUS_PENDING: &str = "pending";
pub const COMMENT_STATUS_APPROVED: &str = "approved";
pub const COMMENT_STATUS_REJECTED: &str = "rejected";
pub const COMMENT_STATUS_SPAM: &str = "spam";

// Series status
pub const SERIES_STATUS_ACTIVE: &str = "active";
pub const SERIES_STATUS_COMPLETED: &str = "completed";
pub const SERIES_STATUS_ARCHIVED: &str = "archived";

// Cache keys
pub const CACHE_KEY_POST_PREFIX: &str = "post:";
pub const CACHE_KEY_CATEGORY_PREFIX: &str = "category:";
pub const CACHE_KEY_TAG_PREFIX: &str = "tag:";
pub const CACHE_KEY_USER_PREFIX: &str = "user:";
pub const CACHE_KEY_POPULAR_POSTS: &str = "popular_posts";
pub const CACHE_KEY_HOT_TAGS: &str = "hot_tags";

// Cache TTL (Time To Live) in seconds
pub const CACHE_TTL_SHORT: usize = 300; // 5 minutes
pub const CACHE_TTL_MEDIUM: usize = 1800; // 30 minutes
pub const CACHE_TTL_LONG: usize = 3600; // 1 hour
pub const CACHE_TTL_VERY_LONG: usize = 86400; // 24 hours

// JWT
pub const JWT_EXPIRATION_HOURS: u64 = 24;

// Rate limiting
pub const RATE_LIMIT_REQUESTS_PER_MINUTE: u32 = 60;
pub const RATE_LIMIT_REQUESTS_PER_HOUR: u32 = 1000;

// Content limits
pub const MAX_TITLE_LENGTH: usize = 200;
pub const MAX_EXCERPT_LENGTH: usize = 500;
pub const MAX_CONTENT_LENGTH: usize = 1_000_000; // 1MB
pub const MAX_COMMENT_LENGTH: usize = 5000;
pub const MAX_BIO_LENGTH: usize = 500;

// Recommendation
pub const SIMILAR_POSTS_LIMIT: usize = 5;
pub const POPULAR_POSTS_LIMIT: usize = 10;
pub const HOT_TAGS_LIMIT: usize = 20;

// Sorting options
pub const SORT_LATEST: &str = "latest";
pub const SORT_POPULAR: &str = "popular";
pub const SORT_HOT: &str = "hot";
pub const SORT_RECOMMENDED: &str = "recommended";

// Comment sorting
pub const COMMENT_SORT_TIME: &str = "time";
pub const COMMENT_SORT_HOT: &str = "hot";
pub const COMMENT_SORT_LIKES: &str = "likes";
