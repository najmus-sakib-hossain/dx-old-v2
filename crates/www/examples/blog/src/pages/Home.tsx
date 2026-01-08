import { posts } from '../data/posts';
import { PostCard } from '../components/PostCard';

export function Home() {
    return (
        <div class="home">
            <section class="hero">
                <h1>Welcome to the Blog</h1>
                <p>Thoughts on web development, Rust, and dx-www.</p>
            </section>

            <section class="posts">
                <h2>Recent Posts</h2>
                <div class="post-grid">
                    {posts.map(post => (
                        <PostCard key={post.slug} post={post} />
                    ))}
                </div>
            </section>
        </div>
    );
}
