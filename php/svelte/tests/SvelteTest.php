<?php

declare(strict_types=1);

namespace Halogen\Svelte\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Svelte\Svelte;
use Halogen\Testing\InteractsWithPanels;
use Inertia\ServiceProvider;
use Orchestra\Testbench\TestCase;
use PHPUnit\Framework\Attributes\Test;

final class SvelteTest extends TestCase
{
    use InteractsWithPanels;

    protected function defineEnvironment($app): void
    {
        config(['app.key' => 'base64:'.base64_encode(str_repeat('k', 32))]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, SveltePanelProvider::class];
    }

    #[Test]
    public function it_serves_every_file_that_the_login_page_loads(): void
    {
        $html = (string) $this->get('/admin/login')->assertOk()->getContent();
        preg_match_all('/(?:href|src)="(?!data:)([^"]+)"/', $html, $urls);

        $this->assertStringContainsString('/assets/Login-', $html);
        foreach ($urls[1] as $url) {
            $response = $this->get(html_entity_decode($url), ['Accept-Encoding' => 'br'])->assertOk();
            $this->assertStringContainsString('immutable', (string) $response->headers->get('Cache-Control'), $url);
        }
    }

    #[Test]
    public function it_conforms(): void
    {
        self::assertRendererConforms(Svelte::class);
    }

    #[Test]
    public function it_shares_its_modules_with_those_of_the_host(): void
    {
        foreach ((new Svelte)->bundle()->shared() as $file) {
            $this->get("/vendor/halogen-svelte/{$file}")->assertOk()->assertHeader('Content-Type', 'text/javascript; charset=utf-8');
        }
    }
}

final class SveltePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')->renderer(Svelte::class)->accessFor('open-admin');
    }
}
