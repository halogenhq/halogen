<?php

declare(strict_types=1);

// The rows of rust/examples/demo/benches/panel/seed.rs, value for value: each follows from its index alone, so a scale
// grows from the one before it.

use App\Enums\CommentStatus;
use App\Enums\Stage;
use App\Enums\SubscriberStatus;
use App\Models\Category;
use App\Models\Comment;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Subscriber;
use App\Models\User;
use Illuminate\Support\Facades\DB;

const FIRST_NAMES = ['Anh', 'Binh', 'Chau', 'Dao', 'Giang', 'Hieu', 'Huong', 'Khanh', 'Linh', 'Long', 'Mai', 'Nam', 'Nhung', 'Phuc', 'Quynh', 'Tam', 'Thao', 'Trang', 'Viet', 'Yen'];
const LAST_NAMES = ['Nguyen', 'Tran', 'Le', 'Pham', 'Hoang', 'Huynh', 'Phan', 'Vu', 'Vo', 'Dang', 'Bui', 'Do', 'Ho', 'Ngo', 'Duong', 'Ly', 'Tan', 'Lim', 'Wong', 'Singh', 'Kumar', 'Silva', 'Garcia', 'Muller', 'Smith'];
const SUBJECTS = ['Rust', 'PostgreSQL', 'React', 'WebAssembly', 'Kubernetes', 'TypeScript', 'SQLite', 'Tokio', 'accessibility', 'observability', 'Laravel', 'MySQL', 'Inertia', 'Tailwind', 'Redis', 'gRPC', 'Linux', 'Vite', 'OAuth', 'Docker'];
const ANGLES = ['{} in production', 'A field guide to {}', "What's new in {}", 'Testing {} the hard way', '{} for the rest of us', 'Scaling {} past a million rows', 'Ten mistakes we made with {}', 'Why we moved to {}', '{}: a year in review', 'Debugging {} at 3 a.m.'];
const REMARKS = [
    'Thanks, this saved me an afternoon.',
    "Could you share the benchmark's setup? I'd like to run it on our hardware.",
    'We hit the same issue last spring and ended up with a very similar fix.',
    "The second example doesn't compile for me on the latest release.",
    'Great write-up. A follow-up on deployment would be welcome.',
    "How does this compare with the approach from last month's issue?",
];

/** The low 64 bits of the product, which PHP would turn into a float. */
function times(int $a, int $b): int
{
    $product = 0;
    for ($at = 0; $at < 4; $at++) {
        for ($with = 0; $at + $with < 4; $with++) {
            $part = (($a >> 16 * $at) & 0xFFFF) * (($b >> 16 * $with) & 0xFFFF);
            $product = plus($product, $part << 16 * ($at + $with));
        }
    }

    return $product;
}

function plus(int $a, int $b): int
{
    $low = ($a & 0xFFFFFFFF) + ($b & 0xFFFFFFFF);

    return ((($a >> 32) + ($b >> 32) + ($low >> 32)) << 32) | ($low & 0xFFFFFFFF);
}

function shifted(int $value, int $by): int
{
    return $by === 0 ? $value : ($value >> $by) & (PHP_INT_MAX >> ($by - 1));
}

/** The remainder of the value taken as unsigned. */
function modulo(int $value, int $by): int
{
    return $value >= 0 ? $value % $by : ((shifted($value, 1) % $by) * 2 + ($value & 1)) % $by;
}

/** SplitMix64: an index's well-spread hash. */
function spread(int $index): int
{
    $hash = plus($index, -0x61C8864680B583EB);
    $hash = times($hash ^ shifted($hash, 30), -0x40A7B892E31B1A47);
    $hash = times($hash ^ shifted($hash, 27), -0x6B2FB644ECCEEE15);

    return $hash ^ shifted($hash, 31);
}

/**
 * @template T
 *
 * @param  list<T>  $items
 * @return T
 */
function pick(array $items, int $hash, int $shift = 0): mixed
{
    return $items[modulo(shifted($hash, $shift), count($items))];
}

/** @param Closure(int): array<string, mixed> $row */
function fill(string $table, int $from, int $to, Closure $row): void
{
    for ($start = $from; $start < $to; $start += 1000) {
        DB::table($table)->insert(array_map($row, range($start, min($start + 1000, $to) - 1)));
    }
}

return function (int $rows): void {
    $now = time();
    // Over the three years before the run.
    $ago = fn (int $hash, int $shift): int => $now - modulo(shifted($hash, $shift), 3 * 365 * 24 * 3600);
    $date = fn (int $at): string => gmdate('Y-m-d H:i:s', $at);
    $forge = Publication::query()->where('slug', 'forge')->firstOrFail();

    fill('subscribers', Subscriber::query()->whereBelongsTo($forge)->count(), $rows, function (int $index) use ($forge, $ago, $date): array {
        $hash = spread($index);
        [$first, $last, $joined] = [pick(FIRST_NAMES, $hash), pick(LAST_NAMES, $hash, 8), $ago($hash, 16)];
        $place = modulo(shifted($hash, 32), 20);
        $status = match (true) {
            $place < 2 => SubscriberStatus::Unsubscribed,
            $place < 5 => SubscriberStatus::Pending,
            $place === 5 => SubscriberStatus::Bounced,
            default => SubscriberStatus::Subscribed,
        };

        return [
            'publication_id' => $forge->id,
            'email' => strtolower("{$first}.{$last}.{$index}@bench.example.org"),
            'first_name' => $first,
            'last_name' => modulo(shifted($hash, 12), 17) === 0 ? null : $last,
            'status' => $status->value,
            'interests' => json_encode([pick(array_keys(Subscriber::EDITIONS), $hash, 20)]),
            'locale' => modulo($hash, 3) === 0 ? 'en' : 'vi',
            'source' => 'website',
            'confirmed_at' => $status === SubscriberStatus::Pending ? null : $date($joined + 2 * 3600),
            'created_at' => $date($joined),
            'updated_at' => $date($joined),
        ];
    });

    $writers = User::query()->oldest('id')->pluck('id')->all();
    $sections = Category::query()->whereBelongsTo($forge)->oldest('id')->pluck('id')->all();
    fill('posts', Post::query()->whereBelongsTo($forge)->count(), $rows, function (int $index) use ($forge, $writers, $sections, $ago, $date): array {
        $hash = spread($index ^ 0x5EED0F9057);
        $subject = pick(SUBJECTS, $hash);
        $title = str_replace('{}', $subject, pick(ANGLES, $hash, 8)).', part '.(intdiv($index, 200) + 1);
        $created = $ago($hash, 16);
        $isPublished = modulo($hash, 2) === 0;

        return [
            'publication_id' => $forge->id,
            'user_id' => pick($writers, $hash, 24),
            'title' => $title,
            'slug' => "bench-{$index}",
            'excerpt' => "How the team behind The Forge works with {$subject}, and what it learned on the way.",
            'content' => "<p>{$title}.</p><h2>Where to start</h2><p>Begin with the smallest change that teaches you something about {$subject}, measure it, and keep the notes: the next person to touch it will thank you. Most of what we learned came from reading the source, not the release notes.</p><p>Next time, the parts we left out.</p>",
            'stage' => ($isPublished ? Stage::Ready : pick([Stage::Pitch, Stage::Draft, Stage::InReview], $hash, 4))->value,
            'published' => $isPublished,
            'reading_time' => 4 + modulo($hash, 15),
            'category_id' => modulo(shifted($hash, 28), 9) === 0 ? null : pick($sections, $hash, 32),
            'published_at' => $isPublished ? $date($created + 24 * 3600) : null,
            'created_at' => $date($created),
            'updated_at' => $date($created),
        ];
    });

    $posts = Post::query()->whereBelongsTo($forge)->oldest('id')->pluck('id')->all();
    fill('comments', Comment::query()->whereIn('post_id', Post::query()->whereBelongsTo($forge)->select('id'))->count(), $rows, function (int $index) use ($posts, $ago, $date): array {
        $hash = spread($index ^ 0xC0FFEE);
        $first = pick(FIRST_NAMES, $hash);
        $place = modulo($hash, 10);
        $at = $date($ago($hash, 24));

        return [
            'post_id' => pick($posts, $hash, 16),
            'author_name' => "{$first} ".pick(LAST_NAMES, $hash, 8),
            'author_email' => strtolower("{$first}.{$index}@bench.example.org"),
            'body' => pick(REMARKS, $hash, 12),
            'status' => (match (true) {
                $place < 3 => CommentStatus::Pending,
                $place === 9 => CommentStatus::Spam,
                default => CommentStatus::Approved,
            })->value,
            'ip_address' => '203.0.113.'.(modulo($hash, 250) + 1),
            'created_at' => $at,
            'updated_at' => $at,
        ];
    });
    // The planner's statistics, as a database that grew over time has them.
    DB::unprepared(DB::getDriverName() === 'pgsql' ? 'vacuum analyze' : 'analyze');
};
