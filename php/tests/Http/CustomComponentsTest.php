<?php

declare(strict_types=1);

use Halogen\Testing\HalogenPage;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\StudioTestCase;
use Illuminate\Support\Facades\File;
use PHPUnit\Framework\AssertionFailedError;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;

uses(StudioTestCase::class);

it("draws the host's components in a form, around its fields and in a row's cells", function () {
    actingAs(user('admin'));
    article()->forceFill(['settings' => ['city' => 'Huế']])->save();
    $list = get('/studio/sketches')->assertOk();
    propsOf($list, 'ResourcesIndexProps');
    $columns = (array) $list->inertiaProps('resource.table.columns');

    expect(data_get($columns, '1'))->toMatchArray(['custom' => 'column', 'component' => 'MapThumb', 'name' => 'settings', 'props' => ['zoom' => 4], 'description' => 'title', 'tooltip' => 'Where it takes place'])
        ->and(data_get($columns, '2'))->toMatchArray(['component' => 'Face', 'name' => 'author__name', 'sortable' => true])
        ->and(data_get($columns, '3'))->toMatchArray(['component' => 'Bar', 'name' => 'length', 'sortable' => true, 'searchable' => true])
        ->and($list->inertiaProps('records.data.0'))->toMatchArray(['settings' => ['city' => 'Huế'], 'length' => mb_strlen((string) Post::query()->sole()->title)]);

    $create = get('/studio/sketches/create')->assertOk();
    $components = (array) $create->inertiaProps('resource.form.components');
    expect(data_get($components, '0'))->toMatchArray(['custom' => 'layout', 'component' => 'Postcard', 'props' => ['stamp' => 'Hà Nội']])
        ->and(data_get($components, '0.children.1'))->toMatchArray(['custom' => 'field', 'component' => 'MapPicker', 'name' => 'settings', 'props' => ['zoom' => 12]])
        ->and(data_get($components, '*.name'))->toBe([null, 'status', 'featured', 'fee']);

    $schema = dirname(__DIR__).'/Fixtures/Studio/map-picker.schema.json';
    $page = HalogenPage::from($create)->assertCustomProps('MapPicker', $schema);
    expect(fn () => $page->assertCustomProps('Postcard', $schema))->toThrow(AssertionFailedError::class, 'map-picker.schema.json refuses the props of [Postcard]')
        ->and(fn () => $page->assertCustomProps('Atlas', $schema))->toThrow(AssertionFailedError::class, 'The page shows no component [Atlas] with props.');
});

it('writes what a component of the host sends only as the column holds it', function () {
    $url = '/studio/sketches/'.article()->id;
    actingAs(user('editor'));
    $values = ['title' => 'Bridges', 'settings' => ['city' => 'Huế'], 'status' => 'published', 'fee' => '40'];
    patch($url, [...$values, 'featured' => true])->assertSessionHasNoErrors()->assertRedirect();
    $post = Post::query()->sole();
    expect($post->getAttribute('settings'))->toBe(['city' => 'Huế', 'seen' => true])->and($post->getAttribute('featured'))->not->toBeTrue()->and($post->getAttribute('fee'))->toBe('40.00');

    patch($url, [...$values, 'settings' => 'Huế', 'status' => 'burnt', 'fee' => ['40']])->assertSessionHasErrors(['settings', 'status', 'fee']);
    patch($url, [...$values, 'status' => ['draft'], 'fee' => 400])->assertSessionHasErrors(['status', 'fee']);
});

it("loads the host's modules on the panel's own copies of what they share", function () {
    $hash = fn (string $file): string => hash_file('xxh64', $file) ?: '';
    $of = fn (string $file): string => "http://localhost/build/studio/{$file}?id=".$hash(public_path("build/studio/{$file}"));
    $shared = fn (string $file): string => "http://localhost/vendor/halogen-plain/runtime/{$file}.js?id=".$hash(dirname(__DIR__)."/Fixtures/renderer/runtime/{$file}.js");
    actingAs(user('admin'));
    $page = get('/studio/sketches')->assertOk();
    $html = (string) $page->getContent();

    preg_match('~<script type="importmap" data-cfasync="false" nonce="[^"]+">(.+?)</script>~', $html, $map);
    expect(json_decode($map[1] ?? '', true))->toBe(['imports' => [
        '@halogenhq/core' => $shared('halogen-core'),
        '@halogenhq/core/registry' => $shared('halogen-core-registry'),
        '@inertiajs/core' => $shared('inertia-core'),
        '@tiptap/core' => $shared('tiptap-core'),
        'plain' => $shared('plain'),
    ]])
        ->and((int) strpos($html, 'importmap'))->toBeLessThan((int) strpos($html, 'modulepreload'))
        ->and($html)->toContain('<link rel="stylesheet" href="'.$of('extensions.css').'">', '<link rel="modulepreload" href="'.$of('extensions.js').'"', '<link rel="modulepreload" href="http://localhost/build/studio/assets/shared-B1.js"')
        ->and(str_contains($html, 'map-picker-C2.js'))->toBeFalse()
        ->and($page->inertiaProps('panel.assetModules'))->toBe([['url' => $of('extensions.js')]]);
});

it('asks a page that is open for the host\'s new build', function () {
    actingAs(user('admin'));
    $public = storage_path('framework/testing/public');
    File::copyDirectory(public_path(), $public);
    app()->usePublicPath($public);
    $page = get('/studio/sketches')->assertOk();
    File::append("{$public}/build/studio/manifest.json", "\n");
    get('/studio/sketches', ['X-Inertia' => 'true', 'X-Inertia-Version' => HalogenPage::from($page)->version])->assertConflict();
});
