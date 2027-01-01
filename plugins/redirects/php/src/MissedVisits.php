<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Http\Request;
use Illuminate\Support\Facades\RateLimiter;
use Illuminate\Support\Str;

/**
 * Counts the visits to what the website has no page at, for as much as a minute allows.
 *
 * @internal
 */
final readonly class MissedVisits
{
    /** How many missing pages the table holds. */
    private const int MOST_PAGES = 10_000;

    public function __construct(private Website $website) {}

    public function keep(Request $request, string $path): void
    {
        // A * in an address that a visitor typed would become a whole section's redirect.
        if (! $this->website->hasMissingPages || ! Address::fits($path) || str_contains($path, '*') || Str::is($this->website->ignoredPaths, $path)
            || ! self::allows('halogen-redirects:visits', 300)) {
            return;
        }
        [$link, $isOwn] = self::linkOf($request);
        $page = MissingPage::query()->where('path', $path);
        if ($page->clone()->increment('hits', 1, ['last_seen_at' => now()]) > 0) {
            if ($isOwn) {
                $page->update(['linked_from' => $link, 'has_own_link' => true]);
            } elseif ($link !== null) {
                $page->whereNull('linked_from')->update(['linked_from' => $link]);
            }

            return;
        }
        if (self::allows('halogen-redirects:pages', 10)) {
            self::makeRoom();
            MissingPage::query()->insertOrIgnore(['path' => $path, 'hits' => 1, 'linked_from' => $link, 'has_own_link' => $isOwn, 'first_seen_at' => now(), 'last_seen_at' => now()]);
        }
    }

    private static function allows(string $key, int $perMinute): bool
    {
        return (bool) RateLimiter::attempt($key, $perMinute, fn (): bool => true);
    }

    /** @return array{string|null, bool} The page that the visitor came from, without its query string, and whether it is the website's own. */
    private static function linkOf(Request $request): array
    {
        $address = (string) preg_replace('/[?#].*$/s', '', (string) $request->headers->get('referer'));
        if (preg_match('~^https?://[^\x00-\x1F\x7F]+$~Du', $address) !== 1 || ! Address::fits($address)) {
            return [null, false];
        }
        $root = $request->root();

        return $address === $root || str_starts_with($address, "{$root}/") ? [Address::pathOf($address), true] : [$address, false];
    }

    /** Deletes the page that was asked for least once the table is full: one that the website doesn't link to first, and never an ignored one. */
    private static function makeRoom(): void
    {
        if (MissingPage::query()->count() >= self::MOST_PAGES) {
            MissingPage::query()->whereNull('ignored_at')->orderBy('has_own_link')->orderBy('hits')->orderBy('last_seen_at')->first()?->delete();
        }
    }
}
