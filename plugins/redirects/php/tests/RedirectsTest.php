<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

use Halogen\Redirects\Address;
use Halogen\Redirects\CheckLink;
use Halogen\Redirects\Redirect;
use Halogen\Redirects\RedirectStatus;
use Halogen\Schema\Status;
use Illuminate\Support\Facades\DB;
use PHPUnit\Framework\Attributes\DataProvider;
use RuntimeException;

final class RedirectsTest extends TestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        $this->appendMiddleware();
        $this->actingAs(Member::who('editor'));
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('redirects');
        $this->assertPanelBoots();
    }

    public function test_every_old_address_leads_straight_to_the_latest(): void
    {
        $post = Post::at('first');
        $post->update(['slug' => 'second']);
        $post->update(['slug' => 'third']);
        $this->assertRedirects(['/posts/first' => '/posts/third', '/posts/second' => '/posts/third']);
        $this->assertDatabaseHas('halogen_redirects', ['owner_type' => Post::class, 'owner_id' => (string) $post->id, 'status' => 'permanent']);

        // Its first address is its page again.
        $post->update(['slug' => 'first']);
        $this->assertRedirects(['/posts/second' => '/posts/first', '/posts/third' => '/posts/first']);
        $this->assertSame(['/posts/second', '/posts/third'], Redirect::of($post)->pluck('from_path')->all());
    }

    public function test_a_whole_url_of_a_page_counts_from_its_path_on(): void
    {
        $post = Post::at('full-first');
        $post->update(['slug' => 'full-second']);
        $post->update(['slug' => 'full-third']);

        $this->assertRedirects(['/posts/full-first' => '/posts/full-third/', '/posts/full-second' => '/posts/full-third/']);
    }

    public function test_a_save_that_keeps_the_address_and_a_draft_keep_nothing(): void
    {
        Post::at('kept')->update(['title' => 'Another title']);
        Post::at('draft-one')->update(['slug' => 'published']);

        $this->assertRedirects([]);
    }

    public function test_a_redirect_that_somebody_added_stays_through_a_rename(): void
    {
        $post = Post::at('sale');
        $this->redirect('/posts/sale', '/offers');
        $this->redirect('/promo', '/posts/sale');
        $post->update(['slug' => 'winter-sale']);

        $this->assertRedirects(['/posts/sale' => '/offers', '/promo' => '/posts/winter-sale']);
    }

    public function test_a_deleted_posts_old_addresses_are_forgotten_once_it_leaves_the_trash(): void
    {
        $post = Post::at('first');
        $post->update(['slug' => 'second']);
        $this->redirect('/promo', '/posts/second');

        $post->delete();
        $this->assertRedirects(['/posts/first' => '/posts/second', '/promo' => '/posts/second']);
        $post->forceDelete();
        $this->assertRedirects(['/promo' => '/posts/second']);
    }

    public function test_an_old_address_is_answered_and_counted(): void
    {
        $about = $this->redirect('/about-us', '/about?tab=team#top');
        $sale = Redirect::query()->create(['from_path' => '/bài cũ', 'to_path' => 'https://shop.example/sale', 'status' => RedirectStatus::Temporary]);
        $this->travel(5)->minutes();

        $this->get('/about-us/?utm_source=mail')->assertStatus(301)
            ->assertHeader('Location', '/about?tab=team&utm_source=mail#top')
            ->assertHeaderContains('Cache-Control', 'no-cache');
        $this->get('/b%C3%A0i%20c%C5%A9')->assertStatus(302)->assertHeader('Location', 'https://shop.example/sale');
        $this->post('/about-us')->assertNotFound();

        $this->assertSame(1, $about->refresh()->hits);
        $counted = Redirect::query()->findOrFail($sale->id);
        $this->assertSame(1, $counted->hits);
        $this->assertNotNull($counted->last_hit_at);
        $this->assertEquals($sale->updated_at, $counted->updated_at);
    }

    public function test_a_section_moves_with_what_is_under_it(): void
    {
        $this->redirect('/blog/*', '/news/*');
        $this->redirect('/blog/2020/*', '/archive');
        $this->redirect('/blog/rust', '/rust');

        foreach ([
            '/blog' => '/news',
            '/blog/go/generics' => '/news/go/generics',
            '/blog/2020/may' => '/archive',
            '/blog/rust' => '/rust',
            '/blog//evil.example' => '/news/evil.example',
        ] as $from => $to) {
            $this->get("http://localhost{$from}")->assertStatus(301)->assertHeader('Location', $to);
        }
        $this->get('/blogger')->assertNotFound();
    }

    public function test_a_section_may_lead_to_a_page_inside_itself(): void
    {
        foreach (['/blog/*' => '/blog', '/events/*' => '/events/archive'] as $from => $to) {
            $this->redirects()->store(['from_path' => $from, 'to_path' => $to, 'status' => 'permanent'])->assertSaved();
        }

        $this->get('/blog/2026/rust')->assertStatus(301)->assertHeader('Location', '/blog');
        $this->get('/events/may')->assertStatus(301)->assertHeader('Location', '/events/archive');
        // The website has no page there, so nothing ends the circle.
        $this->get('/blog')->assertNotFound();
    }

    public function test_a_visit_that_cant_be_counted_is_answered(): void
    {
        $redirect = $this->redirect('/old', '/new');
        DB::beforeExecuting(function (string $query): void {
            if (str_starts_with($query, 'update')) {
                throw new RuntimeException('The database is read-only.');
            }
        });

        $this->get('/old')->assertStatus(301)->assertHeader('Location', '/new');
        $this->assertSame(0, $redirect->refresh()->hits);
    }

    public function test_a_circle_and_the_panels_own_addresses_stay_missing(): void
    {
        $this->redirect('/there', '/back');
        $this->redirect('/back', '/there');
        $this->redirect('/admin/old', '/about');
        $this->redirect('/elsewhere', 'https://evil.example');

        foreach (['/there', '/admin/old', '/elsewhere'] as $path) {
            $this->get($path)->assertNotFound();
        }
        $this->assertDatabaseMissing('halogen_missing_pages', ['path' => '/admin/old']);
    }

    public function test_who_manages_the_redirects_writes_them_and_who_sees_them_reads_them(): void
    {
        $redirect = $this->redirect('/rss', '/feed');
        $sponsors = ['from_path' => 'https://website.example/sponsors/?ref=footer', 'to_path' => '/partners', 'status' => 'temporary'];
        $this->redirects()->index()->assertCanSeeTableRecords($redirect)->assertMissingProp('heading');
        $this->actingAs(Member::who('viewer'));
        $this->redirects()->index()->assertCanSeeTableRecords($redirect);
        $this->redirects()->store($sponsors)->assertNotified(Status::Danger, "You can't change the redirects.");
        $this->actingAs(Member::who('writer'));
        $this->get('/admin/redirects')->assertForbidden();

        $this->actingAs(Member::who('editor'));
        $this->redirects()->store($sponsors)->assertSaved();
        $this->assertDatabaseHas('halogen_redirects', ['from_path' => '/sponsors', 'to_path' => '/partners', 'status' => 'temporary', 'owner_type' => null]);
    }

    #[DataProvider('refusals')]
    public function test_the_form_refuses_what_the_website_cant_answer_with(string $from, string $to, string $field): void
    {
        $this->redirect('/b', '/a');
        $this->redirects()->store(['from_path' => $from, 'to_path' => $to, 'status' => 'permanent'])->assertInvalid([$field]);
        $this->assertRedirects(['/b' => '/a']);
    }

    /** @return list<array{string, string, string}> */
    public static function refusals(): array
    {
        return [
            ['/blog*', '/news', 'from_path'],
            ['/*/blog', '/news', 'from_path'],
            ['/b', '/news', 'from_path'],
            ['/offer', 'offer', 'to_path'],
            ['/offer', '//evil.example', 'to_path'],
            ['/offer', 'https://evil.example', 'to_path'],
            ['/offer', 'https://shop.example.evil.example', 'to_path'],
            ['/offer', '/offers/*', 'to_path'],
            ['/offer', '/offer?again=1', 'to_path'],
            ['/a', '/b', 'to_path'],
            ['/blog/*', '/blog/news/*', 'to_path'],
        ];
    }

    public function test_a_saved_redirect_shortens_those_that_lead_to_it(): void
    {
        $this->redirect('/a', '/b');
        $this->redirects()->store(['from_path' => '/b', 'to_path' => '/c', 'status' => 'permanent'])->assertSaved();

        $this->assertRedirects(['/a' => '/c', '/b' => '/c']);
    }

    public function test_an_edit_keeps_the_redirects_own_address(): void
    {
        $redirect = $this->redirect('/a', '/b');
        $this->redirects()->update($redirect, ['from_path' => '/a', 'to_path' => '/c', 'status' => 'temporary'])->assertSaved();
        $this->redirects()->update($redirect, ['from_path' => '/a', 'to_path' => '/a', 'status' => 'temporary'])->assertInvalid(['to_path']);

        $this->assertRedirects(['/a' => '/c']);
    }

    public function test_the_list_names_the_record_that_kept_each_address(): void
    {
        Post::at('first')->update(['slug' => 'second']);
        $kept = Redirect::query()->sole();
        $added = $this->redirect('/rss', '/feed');

        $page = $this->redirects()->index();
        $states = $this->getJson('/admin/redirects', ['X-Inertia' => 'true', 'X-Inertia-Version' => $page->version, 'X-Inertia-Partial-Component' => $page->component, 'X-Inertia-Partial-Data' => 'lazyStates'])->json('props.lazyStates');
        $this->assertSame('A post', data_get($states, "{$kept->id}.record"));
        $this->assertNull(data_get($states, "{$added->id}.record"));
    }

    public function test_a_pasted_link_says_where_it_leads(): void
    {
        $this->redirect('/old', '/new');
        $this->actingAs(Member::who('viewer'));

        $this->redirects()->callResourceAction(CheckLink::class, ['link' => 'https://website.example/old?utm_source=mail'])->assertNotified(Status::Success, '/old leads to /new, with a 301');
        $this->redirects()->callResourceAction(CheckLink::class, ['link' => '/nowhere'])->assertNotified(Status::Info, '/nowhere has no redirect');
    }

    public function test_a_link_is_looked_up_by_its_path(): void
    {
        foreach ([
            ' https://website.example/posts/a-headline/?utm_source=mail#comments ' => '/posts/a-headline',
            '/posts/a-headline' => '/posts/a-headline',
            'posts/a-headline' => '/posts/a-headline',
            'https://website.example/b%C3%A0i-c%C5%A9' => '/bài-cũ',
            '/share?url=https://example.com/a' => '/share',
            '/%00' => '/%00',
            'https://website.example' => '/',
            '/' => '/',
        ] as $link => $path) {
            $this->assertSame($path, Address::pathOf($link), $link);
        }
    }

    public function test_the_plugin_brings_its_vietnamese(): void
    {
        app()->setLocale('vi');

        $this->assertSame('Trang không tồn tại', __('Missing pages'));
    }
}
