<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Renderer;
use Halogen\Testing\InteractsWithPanels;
use Inertia\ServiceProvider;
use Orchestra\Testbench\TestCase;
use PHPUnit\Framework\Attributes\Test;

abstract class RendererTestCase extends TestCase
{
    use InteractsWithPanels;

    /** @return class-string<Renderer> */
    abstract protected static function renderer(): string;

    protected function setUp(): void
    {
        parent::setUp();
        app()->register(new class(app(), static::renderer()) extends PanelProvider
        {
            /** @param class-string<Renderer> $renderer */
            public function __construct($app, private string $renderer)
            {
                parent::__construct($app);
            }

            public function panel(): Panel
            {
                return Panel::make('admin')->renderer($this->renderer)->accessFor('open-admin');
            }
        });
    }

    protected function defineEnvironment($app): void
    {
        config(['app.key' => 'base64:'.base64_encode(str_repeat('k', 32))]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class];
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
        self::assertRendererConforms(static::renderer());
    }

    #[Test]
    public function it_shares_its_modules_with_those_of_the_host(): void
    {
        $bundle = app()->make(static::renderer())->bundle();
        foreach ($bundle->shared() as $file) {
            $this->get("/vendor/halogen-{$bundle->id}/{$file}")->assertOk()->assertHeader('Content-Type', 'text/javascript; charset=utf-8');
        }
    }
}
