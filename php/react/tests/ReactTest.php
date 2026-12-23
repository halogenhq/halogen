<?php

declare(strict_types=1);

namespace Halogen\React\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Http\Bundle;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Inertia\ServiceProvider;
use Orchestra\Testbench\TestCase;
use PHPUnit\Framework\Attributes\Test;

final class ReactTest extends TestCase
{
    protected function defineEnvironment($app): void
    {
        config(['app.key' => 'base64:'.base64_encode(str_repeat('k', 32))]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, ReactPanelProvider::class];
    }

    #[Test]
    public function it_serves_every_file_that_the_login_page_loads(): void
    {
        $html = (string) $this->get('/admin/login')->assertOk()->getContent();
        preg_match_all('/(?:href|src)="([^"]+)"/', $html, $urls);

        $this->assertStringContainsString('/assets/Login-', $html);
        foreach ($urls[1] as $url) {
            $response = $this->get(html_entity_decode($url), ['Accept-Encoding' => 'br'])->assertOk();
            $this->assertStringContainsString('immutable', (string) $response->headers->get('Cache-Control'), $url);
        }
    }

    #[Test]
    public function it_shares_its_modules_with_those_of_the_host(): void
    {
        foreach (Bundle::specifiers((new React)->bundle()) as $file) {
            $this->get("/vendor/halogen-react/{$file}")->assertOk()->assertHeader('Content-Type', 'text/javascript; charset=utf-8');
        }
    }

    #[Test]
    public function it_holds_the_bundle_of_the_wires_version(): void
    {
        $this->assertStringEqualsFile((new React)->bundle()->directory.'/version.json', '{"schema":1}'."\n");
    }
}

final class ReactPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')->renderer(React::class)->accessFor('open-admin');
    }
}
