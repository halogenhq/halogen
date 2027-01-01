<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Redirects\Redirects;
use Illuminate\Foundation\Application;
use LogicException;

/** An application that says no more than who manages the redirects. */
final class SetupTest extends TestCase
{
    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        $app->make('config')->set('redirects-tests.is_bare', true);
    }

    public function test_the_list_says_that_the_middleware_is_missing_until_it_is_there(): void
    {
        $this->actingAs(Member::who('editor'));
        $this->assertStringContainsString('append AnswerOldLinks', (string) json_encode($this->redirects()->index()->prop('heading')));

        $this->appendMiddleware();
        $this->redirects()->index()->assertMissingProp('heading');
    }

    public function test_the_missing_pages_are_off_by_default(): void
    {
        $this->appendMiddleware();
        $this->get('/nowhere')->assertNotFound();

        $this->assertDatabaseCount('halogen_missing_pages', 0);
        $this->actingAs(Member::who('editor'))->get('/admin/missing-pages')->assertNotFound();
    }

    public function test_who_manages_the_redirects_sees_them_where_the_application_says_no_more(): void
    {
        $this->actingAs(Member::who('editor'))->get('/admin/redirects')->assertOk();
        $this->actingAs(Member::who('viewer'))->get('/admin/redirects')->assertForbidden();
    }

    public function test_one_list_for_every_tenant_takes_a_word(): void
    {
        $this->boot('across', Redirects::make()->acrossTenants());

        $this->expectExceptionObject(new LogicException('Call acrossTenants()'));
        $this->boot('tenants', Redirects::make());
    }

    public function test_another_website_is_named_by_its_scheme_and_host(): void
    {
        $this->expectExceptionObject(new LogicException('names [shop.example]'));
        $this->boot('across', Redirects::make()->acrossTenants()->externalOrigins(['shop.example']));
    }

    public function test_two_panels_share_the_settings(): void
    {
        $this->expectExceptionObject(new LogicException('another panel adds the plugin with other settings'));
        $this->boot('across', Redirects::make()->acrossTenants()->missingPages());
    }

    private function boot(string $id, Redirects $plugin): void
    {
        $panel = Panel::make($id)->renderer(React::class)->accessFor('open-admin')->tenant(Publication::class)->resources([PostResource::class])->plugins([$plugin]);
        // Each has the anonymous class's name, which Laravel registers once unless it is told to.
        app()->register(new class(app(), $panel) extends PanelProvider
        {
            public function __construct(mixed $app, private readonly Panel $panel)
            {
                parent::__construct($app);
            }

            public function panel(): Panel
            {
                return $this->panel;
            }
        }, force: true);
    }
}
