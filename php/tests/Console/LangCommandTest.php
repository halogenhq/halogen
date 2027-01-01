<?php

declare(strict_types=1);

use Halogen\I18n\Catalogs;
use Halogen\Tests\Console\ScratchTestCase;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Lang;
use Illuminate\Support\Str;

uses(ScratchTestCase::class);

it("adds Halogen's messages to a language file and keeps what it holds", function () {
    File::ensureDirectoryExists(lang_path());
    File::put(lang_path('sr_Latn.json'), '{"Zebra": "Zebra", "Save": "Sačuvaj"}');

    ScratchTestCase::command('halogen:lang', ['locale' => 'sr-latn'])->expectsOutputToContain('messages added to [lang/sr_Latn.json]')->assertSuccessful();

    $written = File::get(lang_path('sr_Latn.json'));
    $lines = File::json(lang_path('sr_Latn.json'));
    expect($lines)->toMatchArray(['Save' => 'Sačuvaj', 'Zebra' => 'Zebra', 'Cancel' => ''])
        ->and(array_keys($lines))->toContain(...app(Catalogs::class)->english())
        ->and(Str::before($written, '"Save"'))->toContain('"Cancel"')
        ->and(app(Catalogs::class)->find(null, 'sr-Latn')?->message('actions.save'))->toBe('Sačuvaj');

    ScratchTestCase::command('halogen:lang', ['locale' => 'sr_Latn'])->expectsOutputToContain('No messages to add to [lang/sr_Latn.json]')->assertSuccessful();
    expect(File::get(lang_path('sr_Latn.json')))->toBe($written);
});

it("fills in the community's translations and keeps the application's own", function () {
    File::ensureDirectoryExists(lang_path());
    File::put(lang_path('es_MX.json'), '{"Save": "Grabar", "Cancel": ""}');

    ScratchTestCase::command('halogen:lang', ['locale' => 'es-MX'])
        ->expectsOutputToContain('messages added to [lang/es_MX.json]')
        ->expectsOutputToContain('Nobody who reads the language has reviewed them.')
        ->assertSuccessful();

    expect(File::json(lang_path('es_MX.json')))->toMatchArray(['Save' => 'Grabar', 'Cancel' => 'Cancelar', '1 record' => '1 registro', ':count records' => ':count registros']);
    ScratchTestCase::command('halogen:lang', ['locale' => 'es_MX'])->expectsOutputToContain('No messages to add')->assertSuccessful();
});

it('fills in the texts of the plugins that the application has', function () {
    File::ensureDirectoryExists(base_path('album'));
    File::put(base_path('album/vi.json'), '{"Video": "Video"}');
    Lang::addJsonPath(base_path('album'));

    ScratchTestCase::command('halogen:lang', ['locale' => 'es'])->assertSuccessful();

    $lines = File::json(lang_path('es.json'));
    expect($lines)->toMatchArray(['Video' => 'Vídeo'])
        ->and($lines)->not->toHaveKey('No archives');
});

it('leaves a language that Halogen speaks and a file that it can\'t read', function () {
    ScratchTestCase::command('halogen:lang', ['locale' => 'vi'])->expectsOutputToContain('Halogen has its own messages for [vi]')->assertSuccessful();
    ScratchTestCase::command('halogen:lang', ['locale' => 'en_GB'])->expectsOutputToContain('Halogen has its own messages for [en_GB]')->assertSuccessful();
    ScratchTestCase::command('halogen:lang', ['locale' => '../es'])->expectsOutputToContain('is no language')->assertFailed();
    File::ensureDirectoryExists(lang_path());
    File::put(lang_path('es.json'), '{"Save": ');
    ScratchTestCase::command('halogen:lang', ['locale' => 'es'])->expectsOutputToContain("[lang/es.json] can't be read")->assertFailed();

    expect(File::get(lang_path('es.json')))->toBe('{"Save": ')->and(File::exists(lang_path('vi.json')))->toBeFalse();
});
