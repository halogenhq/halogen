<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

use Halogen\Redirects\AddRedirect;
use Halogen\Redirects\AddRedirects;
use Halogen\Redirects\IgnorePage;
use Halogen\Redirects\MissingPage;
use Halogen\Redirects\ShowPageAgain;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;

final class MissingPagesTest extends TestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        $this->appendMiddleware();
        $this->actingAs(Member::who('editor'));
    }

    public function test_a_missing_page_is_kept_with_the_page_that_links_to_it(): void
    {
        $this->get('/nowhere', ['Referer' => 'https://elsewhere.example/links?session=1'])->assertNotFound();
        $this->assertDatabaseHas('halogen_missing_pages', ['path' => '/nowhere', 'hits' => 1, 'linked_from' => 'https://elsewhere.example/links', 'has_own_link' => false]);
        $this->get('/nowhere?page=2', ['Referer' => 'http://localhost/about?tab=team'])->assertNotFound();
        $this->assertDatabaseHas('halogen_missing_pages', ['path' => '/nowhere', 'hits' => 2, 'linked_from' => '/about', 'has_own_link' => true]);

        foreach (['/wp-login.php', '/.env', '/api/posts', '/posts/*'] as $path) {
            $this->get($path)->assertNotFound();
        }
        $this->assertMissingPages('/nowhere');
    }

    public function test_a_minute_keeps_ten_missing_pages(): void
    {
        foreach (range(1, 12) as $number) {
            $this->get("/nowhere-{$number}")->assertNotFound();
        }
        $this->assertDatabaseCount('halogen_missing_pages', 10);
        $this->travel(61)->seconds();
        $this->get('/nowhere-13')->assertNotFound();
        $this->assertDatabaseCount('halogen_missing_pages', 11);
    }

    public function test_a_full_table_loses_the_page_that_was_asked_for_least(): void
    {
        $page = fn (string $path, int $hits, bool $isLinked = false): array => ['path' => $path, 'hits' => $hits, 'has_own_link' => $isLinked, 'first_seen_at' => now(), 'last_seen_at' => now()];
        $rows = [$page('/linked', 1, true), $page('/rare', 1), ...array_map(fn (int $number): array => $page("/wanted-{$number}", 2), range(3, 10_000))];
        foreach (array_chunk($rows, 500) as $chunk) {
            DB::table('halogen_missing_pages')->insert($chunk);
        }

        $this->get('/nowhere')->assertNotFound();

        $this->assertDatabaseCount('halogen_missing_pages', 10_000);
        $this->assertDatabaseMissing('halogen_missing_pages', ['path' => '/rare']);
        $this->assertDatabaseHas('halogen_missing_pages', ['path' => '/linked']);
        $this->assertDatabaseHas('halogen_missing_pages', ['path' => '/nowhere']);

        MissingPage::query()->update(['ignored_at' => now()]);
        $this->get('/one-too-many')->assertNotFound();
        $this->assertDatabaseCount('halogen_missing_pages', 10_000);
        $this->assertDatabaseMissing('halogen_missing_pages', ['path' => '/one-too-many']);
    }

    public function test_a_missing_page_is_answered_or_ignored(): void
    {
        [$wanted, $scanned] = [$this->missingPage('/wanted'), $this->missingPage('/scanned')];
        $this->missing()->callAction(AddRedirect::class, $wanted, ['to_path' => '/wanted', 'status' => 'permanent'])->assertInvalid(['to_path']);
        $this->actingAs(Member::who('viewer'));
        $this->missing()->callAction(AddRedirect::class, $wanted, ['to_path' => '/found', 'status' => 'permanent'])->assertForbidden();
        $this->assertRedirects([]);

        $this->actingAs(Member::who('editor'));
        $this->missing()->callAction(AddRedirect::class, $wanted, ['to_path' => '/found', 'status' => 'permanent'])->assertSaved();
        $this->assertRedirects(['/wanted' => '/found']);
        $this->assertMissingPages('/scanned');

        $this->missing()->callAction(IgnorePage::class, $scanned)->assertSaved();
        $this->assertNotNull($scanned->refresh()->ignored_at);
        $this->missing()->index()->assertCountTableRecords(0);
        $this->missing()->callAction(ShowPageAgain::class, $scanned)->assertSaved();
        $this->assertNull($scanned->refresh()->ignored_at);
    }

    public function test_the_selected_missing_pages_lead_to_one_address(): void
    {
        $pages = [$this->missingPage('/first'), $this->missingPage('/second')];
        $this->missing()->callBulkAction(AddRedirects::class, $pages, ['to_path' => '/found', 'status' => 'temporary'])->assertSaved();

        $this->assertRedirects(['/first' => '/found', '/second' => '/found']);
        $this->assertDatabaseHas('halogen_redirects', ['from_path' => '/first', 'status' => 'temporary']);
        $this->assertMissingPages();
    }

    public function test_a_section_answers_the_missing_pages_under_it(): void
    {
        foreach (['/blog/rust', '/blog', '/blogger', '/Blog/rust'] as $path) {
            $this->missingPage($path);
        }
        $this->redirects()->store(['from_path' => '/blog/*', 'to_path' => '/news', 'status' => 'permanent'])->assertSaved();

        $this->assertMissingPages('/blogger', '/Blog/rust');
    }

    public function test_the_prune_forgets_what_nobody_asked_for_in_a_month(): void
    {
        $this->missingPage('/stale');
        $this->missingPage('/ignored')->update(['ignored_at' => now()]);
        $this->travel(31)->days();
        $this->missingPage('/fresh');

        $this->assertSame(0, Artisan::call('halogen:prune'));
        $this->assertMissingPages('/fresh', '/ignored');
        $this->assertSame(2, MissingPage::query()->count());
    }
}
