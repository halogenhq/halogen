<?php

declare(strict_types=1);

// Measures The Forge in PHP with the cases of the Rust Forge's bench (rust/examples/demo/benches/panel), under the same
// names and on the same rows, once under PHP-FPM and once under Octane. bench/run.sh starts both servers and runs it.
//
// It grows the subscribers, the posts and
// the comments to each scale of BENCH_ROWS in turn. BENCH_OUT names the JSON report, and BENCH_BASELINE an earlier one,
// against which the summary lists where a case's queries, policy calls, payload or median grew. The run fails only when a
// case's request fails.

use App\Enums\Role;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Subscriber;
use App\Models\User;
use Illuminate\Contracts\Console\Kernel;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use PragmaRX\Google2FA\Google2FA;

require __DIR__.'/../vendor/autoload.php';
(require __DIR__.'/../bootstrap/app.php')->make(Kernel::class)->bootstrap();
// A search folds accents, which PostgreSQL does with an extension.
if (DB::getDriverName() === 'pgsql') {
    DB::statement('create extension if not exists unaccent');
}
$grow = require __DIR__.'/seed.php';

const SUBSCRIBERS = '/admin/forge/subscribers';
const POSTS = '/admin/forge/posts';
// A page of the subscribers list, which a bulk delete selects.
const PAGE_OF_READERS = 50;

/** What a browser keeps of one user at one server. */
final class Browser
{
    private CurlHandle $curl;

    public string $version = '';

    /** @var array<string, float> What the last requests cost, from bench/index.php. */
    public array $cost = [];

    public float $ms = 0;

    public string $body = '';

    /** Where the last answer sends the browser. */
    public string $location = '';

    public function __construct(private readonly string $server, User $user)
    {
        $this->curl = curl_init();
        curl_setopt_array($this->curl, [CURLOPT_RETURNTRANSFER => true, CURLOPT_COOKIEFILE => '', CURLOPT_HEADERFUNCTION => function ($curl, string $line): int {
            [$name, $value] = [...explode(':', strtolower($line), 2), ''];
            if ($name === 'location' || $name === 'x-inertia-location') {
                $this->location = trim(explode(':', $line, 2)[1]);
            }
            if (str_starts_with($name, 'x-bench-')) {
                $name = substr($name, 8);
                $this->cost[$name] = in_array($name, ['boot', 'memory'], true) ? max($this->cost[$name] ?? 0, (float) $value) : ($this->cost[$name] ?? 0) + (float) $value;
            }

            return strlen($line);
        }]);
        $this->send('POST', '/admin/login', body: ['email' => $user->email, 'password' => 'password']);
        if (str_ends_with($this->location, '/challenge')) {
            // A code passes once, and this user logs in to each server.
            User::query()->whereKey($user->id)->update(['app_authentication_last_step' => null]);
            $this->send('POST', '/admin/multi-factor-authentication/challenge', body: ['provider' => 'app', 'code' => (new Google2FA)->getCurrentOtp((string) $user->app_authentication_secret)]);
        }
        $this->version = $this->page('/admin/forge')['version'];
    }

    /**
     * @param  array<string, string>  $headers
     * @param  array<string, mixed>|null  $body
     */
    public function send(string $method, string $path, array $headers = [], ?array $body = null): string
    {
        $headers += ['Sec-Fetch-Site' => 'same-origin', 'Accept' => 'application/json', 'Accept-Encoding' => 'identity']
            + ($body === null ? [] : ['Content-Type' => 'application/json'])
            + ($this->version !== '' ? ['X-Inertia' => 'true', 'X-Inertia-Version' => $this->version] : []);
        curl_setopt_array($this->curl, [
            CURLOPT_URL => str_starts_with($path, 'http') ? $path : $this->server.$path,
            CURLOPT_HTTPHEADER => array_map(fn (string $name, string $value): string => "{$name}: {$value}", array_keys($headers), $headers),
            // The moderator's default view redirects the list to its tab, which the browser follows. A write's answer is its redirect.
            CURLOPT_FOLLOWLOCATION => $body === null,
        ] + ($body === null ? [CURLOPT_HTTPGET => true] : [CURLOPT_POST => true, CURLOPT_POSTFIELDS => json_encode($body, JSON_THROW_ON_ERROR)]));
        $this->location = '';
        $this->body = (string) curl_exec($this->curl);
        $this->ms += curl_getinfo($this->curl, CURLINFO_TOTAL_TIME) * 1000;
        $status = curl_getinfo($this->curl, CURLINFO_RESPONSE_CODE);
        if (($status < 200 || $status >= 400) && $this->location === '') {
            throw new RuntimeException("{$method} {$path} answered {$status} ".substr($this->body, 0, 300));
        }

        return $this->body;
    }

    /** @return array<string, mixed> */
    public function page(string $path): array
    {
        $body = $this->send('GET', $path);
        if ($this->version === '') {
            preg_match('~<script data-page="app"[^>]*>(.*?)</script>~s', $body, $found) || throw new RuntimeException("{$path} holds no page.");
            $body = $found[1];
        }

        return json_decode($body, true, flags: JSON_THROW_ON_ERROR);
    }
}

final class Suite
{
    /** @var array<string, array<string, mixed>> */
    public array $cases = [];

    /** @var list<array{name: string, error: string}> */
    public array $failed = [];

    private readonly Publication $forge;

    /**
     * @param  array<string, string>  $servers  Each server's address by its name, `fpm` or `octane`.
     */
    public function __construct(private readonly array $servers, private readonly float $seconds)
    {
        $this->forge = Publication::query()->where('slug', 'forge')->firstOrFail();
    }

    public function run(): void
    {
        foreach ($this->servers as $name => $address) {
            [$admin, $moderator] = array_map(fn (Role $role): Browser => new Browser($address, User::query()->where('role', $role)->oldest('id')->firstOrFail()), [Role::Admin, Role::Moderator]);
            $this->subscribers($name, $moderator);
            $this->posts($name, $admin);
            $this->visit($name, 'comments: list', $moderator, '/admin/forge/comments');
            $this->visit($name, 'dashboard', $admin, '/admin/forge');
        }
    }

    // Each visit is the partial reload that the browser makes for the records, as in the other benches.
    private function subscribers(string $server, Browser $browser): void
    {
        $list = SUBSCRIBERS.'?per_page='.PAGE_OF_READERS;
        $reload = ['X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'records'];
        $readers = Subscriber::query()->whereBelongsTo($this->forge);
        $total = $readers->count();
        $this->visit($server, 'subscribers: list', $browser, $list, $reload);
        $this->visit($server, 'subscribers: search', $browser, "{$list}&search=pham", $reload);
        $this->visit($server, 'subscribers: sort by name', $browser, "{$list}&sort=first_name", $reload);
        $this->visit($server, 'subscribers: filter', $browser, "{$list}&filter[status]=pending&filter[confirmed_at]=false", $reload);
        // A page deep in the list, turned from the one before it, which carries the total that the list counted.
        $this->visit($server, 'subscribers: deep page', $browser, "{$list}&page=".max(intdiv(intdiv($total, PAGE_OF_READERS), 2), 1)."&total={$total}", $reload);

        $last = Subscriber::query()->max('id');
        $added = Subscriber::query()->where('id', '>', $last);
        // A reader the team adds from a meetup's sign-up sheet, who confirmed there.
        $this->measure($server, 'subscribers: store', $browser, function (int $n) use ($browser, $last): Closure {
            return fn (): string => $browser->send('POST', SUBSCRIBERS, body: ['email' => "added.{$n}.{$last}@bench.example.org", 'first_name' => 'Mai', 'status' => 'subscribed', 'interests' => ['events']]);
        }, function (int $sent) use ($added): ?string {
            $rows = $added->clone()->delete();

            return $rows === $sent ? null : "{$rows} subscribers were added by {$sent} requests";
        });
        // A page of readers deleted at once, from rows added for each request and gone after it.
        $this->measure($server, 'subscribers: bulk delete', $browser, function (int $n) use ($browser, $added, $last): Closure {
            Subscriber::query()->insert(array_map(fn (int $at): array => ['publication_id' => $this->forge->id, 'email' => "leaving.{$n}.{$at}.{$last}@bench.example.org", 'first_name' => 'Leaving', 'interests' => '[]'], range(1, PAGE_OF_READERS)));
            $keys = $added->clone()->pluck('id')->map(strval(...))->all();

            return fn (): string => $browser->send('POST', SUBSCRIBERS.'/bulk-actions/delete', body: ['keys' => $keys, 'input' => (object) []]);
        }, function () use ($added): ?string {
            $rows = $added->clone()->delete();

            return $rows === 0 ? null : "{$rows} selected subscribers were left";
        });
    }

    private function posts(string $server, Browser $browser): void
    {
        $posts = Post::query()->whereBelongsTo($this->forge);
        $total = $posts->count();
        $bell = ['X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'unreadDatabaseNotificationsCount'];
        $this->visit($server, 'posts: list', $browser, POSTS);
        $this->visit($server, 'posts: list of 50', $browser, POSTS.'?per_page=50');
        // A visit back to the list, whose schema and sidebar the browser keeps from the one before.
        $this->visit($server, 'posts: list again', $browser, POSTS, ['X-Inertia-Except-Once-Props' => implode(',', array_keys($browser->page(POSTS)['onceProps'] ?? []))]);
        $this->visit($server, 'posts: search', $browser, POSTS.'?search=kubernetes');
        $this->visit($server, 'posts: search an author', $browser, POSTS.'?search=linh+tran');
        // The oldest posts, on the list's last page, which the list reads from its end.
        $this->visit($server, 'posts: last page', $browser, POSTS.'?page='.intdiv($total + 9, 10)."&total={$total}");
        $this->visit($server, 'posts: sort by title', $browser, POSTS.'?sort=title');
        $this->visit($server, 'posts: sort by author', $browser, POSTS.'?sort=user__name');
        $this->visit($server, 'posts: filter', $browser, POSTS.'?filter[published]=true');
        $this->visit($server, 'posts: bell reload', $browser, POSTS, $bell);
        $this->visit($server, 'posts: edit', $browser, POSTS.'/'.$posts->max('id').'/edit');
        // The CSV of the whole list, which the browser downloads from the link that the export answers. Above the export's
        // row cap the queue writes it, and the sample runs its jobs. A user starts ten exports a minute, so each sample
        // forgets the last.
        $this->measure($server, $total > 50_000 ? 'posts: queued export' : 'posts: export', $browser, function () use ($browser): Closure {
            Cache::flush();

            return function () use ($browser): void {
                $browser->send('POST', POSTS.'/exports', ['Referer' => POSTS], ['format' => 'csv']);
                if (str_contains($browser->location, '/exports/')) {
                    $browser->send('GET', $browser->location);

                    return;
                }
                $started = microtime(true);
                Artisan::call('queue:work', ['--stop-when-empty' => true]);
                $browser->ms += (microtime(true) - $started) * 1000;
            };
        });
    }

    /** @param array<string, string> $headers */
    private function visit(string $server, string $name, Browser $browser, string $path, array $headers = []): void
    {
        $this->measure($server, $name, $browser, fn (): Closure => fn (): string => $browser->send('GET', str_replace(['[', ']'], ['%5B', '%5D'], $path), $headers));
    }

    /**
     * @param  Closure(int): Closure  $prepare  What it does stays out of the numbers of the requests it returns.
     * @param  (Closure(int): ?string)|null  $finish
     */
    private function measure(string $server, string $name, Browser $browser, Closure $prepare, ?Closure $finish = null): void
    {
        try {
            // The first requests warm the worker as a running server is.
            [$took, $cost, $sent, $until] = [[], [], 0, microtime(true) + $this->seconds];
            while (count($took) < 10 || microtime(true) < $until) {
                $send = $prepare(++$sent);
                [$browser->ms, $browser->cost] = [0, []];
                $send();
                if ($sent > 2) {
                    $took[] = $browser->ms;
                    foreach ($browser->cost as $key => $value) {
                        $cost[$key][] = $value;
                    }
                }
            }
            $why = $finish === null ? null : $finish($sent);
        } catch (RuntimeException $e) {
            $why = $e->getMessage();
        }
        if ($why !== null) {
            $this->failed[] = ['name' => "{$name} under {$server}", 'error' => $why];

            return;
        }
        $median = fn (string $of): float => percentile($cost[$of] ?? [0.0], 50);
        $this->cases[$name] = ($this->cases[$name] ?? ['name' => $name]) + ($server === 'octane'
            ? ['octane_p50_ms' => round(percentile($took, 50), 1), 'octane_p99_ms' => round(percentile($took, 99), 1)]
            : [
                'samples' => count($took), 'p50_ms' => round(percentile($took, 50), 1), 'p99_ms' => round(percentile($took, 99), 1),
                'cpu_ms' => round($median('cpu'), 1), 'boot_ms' => round($median('boot'), 1), 'queries' => (int) $median('queries'),
                'policy_calls' => (int) $median('policy-calls'), 'bytes' => strlen($browser->body), 'gzip_bytes' => strlen((string) gzencode($browser->body)),
                'memory_kb' => (int) $median('memory'),
            ]);
    }
}

/**
 * By nearest rank.
 *
 * @param  non-empty-list<float>  $values
 */
function percentile(array $values, int $percent): float
{
    sort($values);

    return $values[max(intdiv(count($values) * $percent + 99, 100), 1) - 1];
}

function kilobytes(int $bytes): string
{
    return number_format($bytes / 1024, 1).' KB';
}

$report = ['language' => 'php', 'engine' => DB::getDriverName(), 'server' => ['php' => PHP_VERSION, 'version' => DB::connection()->getServerVersion()], 'scales' => []];
$text = '';
foreach (array_map(intval(...), explode(',', getenv('BENCH_ROWS') ?: '10000')) as $rows) {
    $rows > 0 || exit('BENCH_ROWS is a list of numbers of rows.'.PHP_EOL);
    $started = microtime(true);
    $grow($rows);
    $seeded = round(microtime(true) - $started, 1);
    $suite = new Suite(['fpm' => (string) getenv('BENCH_FPM'), 'octane' => (string) getenv('BENCH_OCTANE')], (float) (getenv('BENCH_SECONDS') ?: 5));
    $suite->run();
    $report['scales'][] = ['rows' => $rows, 'seed_seconds' => $seeded, 'cases' => array_values($suite->cases), 'failed' => $suite->failed];

    $text .= "### PHP on {$report['engine']} at ".number_format($rows)." rows\n\nSubscribers, posts and comments, ".number_format($rows).' each. PHP '.PHP_VERSION.", {$report['engine']} {$report['server']['version']}.\n\n";
    $text .= "| Case | Samples | p50 | p99 | CPU | Boot | Queries | Policy calls | Payload | gzip | Memory | Octane p50 | Octane p99 |\n|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|\n";
    foreach ($suite->cases as $case) {
        $ms = fn (string $key): string => isset($case[$key]) ? "{$case[$key]} ms" : '';
        $text .= '| '.implode(' | ', [
            $case['name'], $case['samples'] ?? '', $ms('p50_ms'), $ms('p99_ms'), $ms('cpu_ms'), $ms('boot_ms'), $case['queries'] ?? '', $case['policy_calls'] ?? '',
            kilobytes($case['bytes'] ?? 0), kilobytes($case['gzip_bytes'] ?? 0), kilobytes(($case['memory_kb'] ?? 0) * 1024), $ms('octane_p50_ms'), $ms('octane_p99_ms'),
        ])." |\n";
    }
    foreach ($suite->failed as $failed) {
        $text .= "\nFailed: {$failed['name']}, which {$failed['error']}.\n";
    }
    $text .= "\n";
}

$baseline = getenv('BENCH_BASELINE') ? json_decode((string) file_get_contents(getenv('BENCH_BASELINE')), true, flags: JSON_THROW_ON_ERROR) : ['scales' => []];
$costlier = [];
foreach ($report['scales'] as $scale) {
    $before = array_column(array_find($baseline['scales'], fn (array $was): bool => $was['rows'] === $scale['rows'])['cases'] ?? [], null, 'name');
    foreach ($scale['cases'] as $case) {
        foreach (['queries' => 'queries', 'policy_calls' => 'policy calls', 'bytes' => 'bytes', 'p50_ms' => 'ms at p50', 'octane_p50_ms' => 'ms at p50 under Octane'] as $key => $unit) {
            [$was, $is] = [$before[$case['name']][$key] ?? null, $case[$key] ?? null];
            $isCostlier = $was !== null && $is !== null && match (true) {
                $key === 'bytes' => $is > $was * 1.05,
                // Above the noise.
                str_ends_with($key, '_ms') => $is > $was + 5 && $is > $was * 1.3,
                default => $is > $was,
            };
            if ($isCostlier) {
                $costlier[] = '- '.number_format($scale['rows'])." rows, {$case['name']}: {$is} {$unit}, up from {$was}";
            }
        }
    }
}
if ($costlier !== []) {
    $text .= "### Costlier than the baseline\n\n".implode("\n", $costlier)."\n";
}
echo $text;
if (getenv('GITHUB_STEP_SUMMARY')) {
    file_put_contents(getenv('GITHUB_STEP_SUMMARY'), $text, FILE_APPEND);
}
if (getenv('BENCH_OUT')) {
    @mkdir(dirname(getenv('BENCH_OUT')), recursive: true);
    file_put_contents(getenv('BENCH_OUT'), json_encode($report, JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT)."\n");
}
exit(array_filter(array_column($report['scales'], 'failed')) === [] ? 0 : 1);
