<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Closure;
use Halogen\MediaLibrary\MediaLibrary;
use Halogen\MediaLibrary\MediaProperty;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use LogicException;
use PHPUnit\Framework\AssertionFailedError;
use PHPUnit\Framework\Attributes\DataProvider;

final class BootTest extends TestCase
{
    #[DataProvider('refusals')]
    public function test_a_panel_refuses_to_boot_with(Closure $panel, string $problem): void
    {
        $refusal = '';
        try {
            $this->boot($panel());
            $this->assertPanelBoots('one');
        } catch (LogicException|AssertionFailedError $refused) {
            $refusal = $refused->getMessage();
        }
        $this->assertStringContainsString($problem, $refusal);
    }

    /** @return array<string, array{Closure(): Panel, string}> */
    public static function refusals(): array
    {
        $panel = fn (): Panel => Panel::make('one')->renderer(React::class)->accessFor('open-admin');

        return [
            'a page of every tenant\'s media' => [fn () => $panel()->tenant(Publication::class)->plugins([MediaLibrary::make()]), 'lists every tenant\'s. Call acrossTenants()'],
            'a model without media' => [fn () => $panel()->resources([self::of(Member::class, 'photos')])->plugins([MediaLibrary::make()]), 'which has none. Implement Spatie\'s HasMedia'],
            'a collection that the model lacks' => [fn () => $panel()->resources([self::of(Meetup::class, 'fotos')])->plugins([MediaLibrary::make()]), 'keeps the media collection [fotos]'],
            'two properties with one key' => [fn () => $panel()->plugins([MediaLibrary::make()->properties([MediaProperty::caption(), MediaProperty::make('caption')])]), 'has two properties with the key [caption]'],
            'a key with a dot' => [fn () => $panel()->plugins([MediaLibrary::make()->properties([MediaProperty::caption()->key('texts.caption')])]), 'has a property with the key [texts.caption]'],
            'a key of Spatie\'s' => [fn () => $panel()->plugins([MediaLibrary::make()->properties([MediaProperty::make('custom_headers')])]), 'which Spatie reads for itself'],
            'a field that offers every tenant\'s media' => [fn () => $panel()->tenant(Publication::class)->resources([MeetupResource::class])->plugins([MediaLibrary::make()->withoutMediaPage()]), 'has existingMedia() in a panel with tenants'],
        ];
    }

    public function test_a_panel_with_tenants_boots_once_the_page_crosses_them_or_is_left_out(): void
    {
        $this->expectNotToPerformAssertions();
        foreach (['across' => MediaLibrary::make()->acrossTenants(), 'without' => MediaLibrary::make()->withoutMediaPage()] as $id => $plugin) {
            $this->boot(Panel::make($id)->renderer(React::class)->accessFor('open-admin')->tenant(Publication::class)->plugins([$plugin]));
        }
    }

    public function test_a_page_that_searches_the_texts_boots(): void
    {
        $this->expectNotToPerformAssertions();
        $texts = [MediaProperty::alternativeText()->translatable(), MediaProperty::credit()];
        $this->boot(Panel::make('one')->renderer(React::class)->accessFor('open-admin')->contentLocale('en', 'English')->contentLocale('vi', 'Vietnamese')->plugins([MediaLibrary::make()->properties($texts)]));
        $this->assertPanelBoots('one');
    }

    public function test_the_panel_allows_the_addresses_of_spaties_disks_beside_the_hosts(): void
    {
        foreach (['photos', 'thumbs', 'scans'] as $disk) {
            config(["filesystems.disks.{$disk}" => ['driver' => 'local', 'root' => storage_path('app'), 'url' => "https://{$disk}.example.com"]]);
        }
        config(['media-library.disk_name' => 'photos', 'media-library.conversions_disk_name' => 'thumbs']);
        $this->boot(Panel::make('one')->renderer(React::class)->accessFor('open-admin')->plugins([MediaLibrary::make()])->contentSecurityPolicyDisk('scans'));

        $policy = (string) $this->get('/one/login')->headers->get('Content-Security-Policy');

        foreach (['photos', 'thumbs', 'scans'] as $disk) {
            $this->assertSame(2, substr_count($policy, "https://{$disk}.example.com"), $policy);
        }
    }

    private function boot(Panel $panel): void
    {
        $provider = new class(app(), $panel) extends PanelProvider
        {
            public function __construct(mixed $app, private readonly Panel $panel)
            {
                parent::__construct($app);
            }

            public function panel(): Panel
            {
                return $this->panel;
            }
        };
        app()->register($provider);
    }

    /**
     * @param  class-string<Member|Meetup>  $model
     * @return class-string<\Halogen\Resource<*>>
     */
    private static function of(string $model, string $collection): string
    {
        MisplacedResource::$of = $model;
        MisplacedResource::$collection = $collection;

        return MisplacedResource::class;
    }
}
