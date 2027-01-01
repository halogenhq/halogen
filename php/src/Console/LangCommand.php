<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\I18n\Catalogs;
use Illuminate\Console\Command;
use Illuminate\Contracts\Console\PromptsForMissingInput;
use Illuminate\Contracts\Filesystem\FileNotFoundException;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Str;
use JsonException;

final class LangCommand extends Command implements PromptsForMissingInput
{
    use ReadsText;

    protected $signature = 'halogen:lang
    {locale : The language to translate into, such as es or pt_BR}';

    protected $description = 'Add Halogen\'s messages to a language file to translate';

    public function __construct(private readonly Filesystem $files)
    {
        parent::__construct();
    }

    public function handle(Catalogs $catalogs): int
    {
        $locale = $this->textArgument('locale');
        if (! Catalogs::isLocale($locale)) {
            $this->components->error("[{$locale}] is no language: give one such as es or pt_BR.");

            return self::FAILURE;
        }
        if (Catalogs::ships($locale)) {
            $this->components->info("Halogen has its own messages for [{$locale}].");

            return self::SUCCESS;
        }
        $path = $this->file($locale);
        $shown = Str::after($path, $this->laravel->basePath().DIRECTORY_SEPARATOR);
        try {
            $lines = $this->files->exists($path) ? $this->files->json($path, JSON_THROW_ON_ERROR) : [];
        } catch (FileNotFoundException|JsonException $error) {
            $this->components->error("[{$shown}] can't be read: {$error->getMessage()}.");

            return self::FAILURE;
        }
        $missing = array_diff_key(array_fill_keys($catalogs->english(), ''), $lines);
        [$translations, $reviewers] = $catalogs->community($locale);
        $filled = array_diff_key($translations, array_filter($lines, fn (mixed $line): bool => $line !== ''));
        $added = count(array_diff_key($missing + $filled, $lines));
        if ($added + count($filled) === 0) {
            $this->components->info("No messages to add to [{$shown}].");

            return self::SUCCESS;
        }
        $lines = array_replace($lines, $missing, $filled);
        uksort($lines, fn (int|string $a, int|string $b): int => [mb_strtolower((string) $a), (string) $a] <=> [mb_strtolower((string) $b), (string) $b]);
        $this->files->ensureDirectoryExists(dirname($path));
        $this->files->put($path, json_encode($lines, JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE)."\n");
        if ($added > 0) {
            $this->components->info($added.' '.Str::plural('message', $added)." added to [{$shown}].");
        }
        if ($filled !== []) {
            $reviewed = $reviewers === [] ? 'Nobody who reads the language has reviewed them.' : 'Reviewed by '.implode(', ', $reviewers).'.';
            $this->components->info('Translated by the community: '.count($filled).". {$reviewed}");
        }

        return self::SUCCESS;
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['locale' => 'Which language do you translate into, such as es or pt_BR?'];
    }

    private function file(string $locale): string
    {
        return Catalogs::file($this->laravel->langPath(), $locale) ?? $this->laravel->langPath("{$locale}.json");
    }
}
