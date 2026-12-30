<?php

declare(strict_types=1);

use Halogen\I18n\Catalogs;
use Halogen\Tests\Console\ScratchTestCase;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Str;

uses(ScratchTestCase::class);

it("adds Halogen's messages to a language file and keeps what it holds", function () {
    File::ensureDirectoryExists(lang_path());
    File::put(lang_path('pt_BR.json'), '{"Zebra": "Zebra", "Save": "Salvar"}');

    ScratchTestCase::command('halogen:lang', ['locale' => 'pt-br'])->expectsOutputToContain('messages added to [lang/pt_BR.json]')->assertSuccessful();

    $written = File::get(lang_path('pt_BR.json'));
    $lines = File::json(lang_path('pt_BR.json'));
    expect($lines)->toMatchArray(['Save' => 'Salvar', 'Zebra' => 'Zebra', 'Cancel' => ''])
        ->and(array_keys($lines))->toContain(...app(Catalogs::class)->english())
        ->and(Str::before($written, '"Save"'))->toContain('"Cancel"')
        ->and(app(Catalogs::class)->find(null, 'pt-BR')?->message('actions.save'))->toBe('Salvar');

    ScratchTestCase::command('halogen:lang', ['locale' => 'pt_BR'])->expectsOutputToContain('No messages to add to [lang/pt_BR.json]')->assertSuccessful();
    expect(File::get(lang_path('pt_BR.json')))->toBe($written);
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
