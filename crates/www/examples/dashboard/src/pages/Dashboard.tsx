import { useContext } from 'dx';
import { Sidebar } from '../components/Sidebar';
import { AuthContext } from '../components/AuthProvider';

export function Dashboard() {
    const auth = useContext(AuthContext);

    const stats = [
        { label: 'Total Users', value: '1,234', change: '+12%' },
        { label: 'Active Sessions', value: '567', change: '+5%' },
        { label: 'Revenue', value: '$12,345', change: '+8%' },
        { label: 'Conversion', value: '3.2%', change: '-2%' },
    ];

    return (
        <div class="dashboard-layout">
            <Sidebar />
            <main class="dashboard-main">
                <header class="dashboard-header">
                    <h1>Dashboard</h1>
                    <p>Welcome back, {auth?.user?.name}!</p>
                </header>

                <section class="stats-grid">
                    {stats.map(stat => (
                        <div key={stat.label} class="stat-card">
                            <h3>{stat.label}</h3>
                            <p class="value">{stat.value}</p>
                            <span class={`change ${stat.change.startsWith('+') ? 'positive' : 'negative'}`}>
                                {stat.change}
                            </span>
                        </div>
                    ))}
                </section>

                <section class="recent-activity">
                    <h2>Recent Activity</h2>
                    <ul class="activity-list">
                        <li>
                            <span class="time">2 min ago</span>
                            <span class="event">New user registered</span>
                        </li>
                        <li>
                            <span class="time">15 min ago</span>
                            <span class="event">Order #1234 completed</span>
                        </li>
                        <li>
                            <span class="time">1 hour ago</span>
                            <span class="event">System backup completed</span>
                        </li>
                        <li>
                            <span class="time">3 hours ago</span>
                            <span class="event">New feature deployed</span>
                        </li>
                    </ul>
                </section>
            </main>
        </div>
    );
}
