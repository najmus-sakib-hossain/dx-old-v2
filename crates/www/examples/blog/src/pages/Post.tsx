import { useParams, Link } from 'dx/router';
import { posts } from '../data/posts';

export function Post() {
    const { slug } = useParams<{ slug: string }>();
    const post = posts.find(p => p.slug === slug);

    if (!post) {
        return (
            <div class="not-found">
                <h1>Post Not Found</h1>
                <p>The post you're looking for doesn't exist.</p>
                <Link to="/">Back to Home</Link>
            </div>
        );
    }

    return (
        <article class="post">
            <header>
                <h1>{post.title}</h1>
                <div class="meta">
                    <time dateTime={post.date}>{formatDate(post.date)}</time>
                    <span class="author">by {post.author}</span>
                </div>
                {post.tags && (
                    <div class="tags">
                        {post.tags.map(tag => (
                            <span key={tag} class="tag">{tag}</span>
                        ))}
                    </div>
                )}
            </header>

            <div class="content">
                {post.content.split('\n\n').map((paragraph, i) => (
                    <p key={i}>{paragraph}</p>
                ))}
            </div>

            <footer>
                <Link to="/" class="back-link">← Back to all posts</Link>
            </footer>
        </article>
    );
}

function formatDate(dateString: string): string {
    const date = new Date(dateString);
    return date.toLocaleDateString('en-US', {
        year: 'numeric',
        month: 'long',
        day: 'numeric',
    });
}
