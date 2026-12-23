<?php

declare(strict_types=1);

namespace Halogen\Console;

use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

final class PageMakeCommand extends GeneratorCommand
{
    use WritesComponents;

    protected $signature = 'make:halogen-page
    {name : The page, such as Settings}
    {--form : Fill a form that the user saves}
    {--read-only : Show what the page reads, with nothing to save}
    {--custom : Draw the page in a component of your own}
    {--element : With --custom, write the component as a custom element, which imports no framework}
    {--profile : Write the page of the user\'s own account}
    {--registration : Write the page where a guest creates an account}
    {--panel=admin : The ID of the panel whose directory the page goes to}
    {--f|force : Replace the page if it exists}';

    protected $description = 'Create a page of a panel';

    protected $type = 'Page';

    public function handle(): ?bool
    {
        $kinds = array_keys(array_filter(['--form' => $this->option('form'), '--read-only' => $this->option('read-only'), '--custom' => $this->option('custom'), '--profile' => $this->option('profile'), '--registration' => $this->option('registration')]));
        if (count($kinds) > 1) {
            $this->components->error('A page is of one kind: pass one of '.implode(' and ', $kinds).'.');

            return false;
        }
        if ($this->option('element') && $kinds !== ['--custom']) {
            $this->components->error('--element writes the component of a custom page: pass --custom.');

            return false;
        }
        if ($this->isOfAccount() && $this->user() === null) {
            $this->components->error('The panel\'s guard has no Eloquent user: write the page yourself.');

            return false;
        }
        $page = $this->qualifyClass($this->getNameInput());
        $name = Str::beforeLast(class_basename($page), 'Page');
        $data = $this->dataClass($page);
        if (! $this->isCustom() && $this->hasData() && ! $this->option('force') && $this->files->exists($this->getPath($data))) {
            $this->components->error("[{$data}] already exists.");

            return false;
        }
        if ($this->isCustom() && (! $this->findsRenderer() || $this->refusesExisting($this->componentFiles($name, isPage: true)))) {
            return false;
        }
        if (parent::handle() === false) {
            return false;
        }
        if ($this->hasData()) {
            $contents = $this->files->get($this->stubPath($this->isOfAccount() ? 'page-account-data' : 'page-data'));
            $this->files->put($this->getPath($data), $this->replaceNamespace($contents, $data)->replaceClass($contents, $data));
        }
        if ($this->isCustom()) {
            $this->writeComponent($name, 'page');
        }
        if ($this->isOfAccount()) {
            $this->components->bulletList([
                $this->option('profile') ? "Call profile({$name}Page::class) on the panel." : "Call registration({$name}Page::class) on the panel.",
                ...($this->option('registration') ? ['Whoever registers opens the panel only where its ability lets them.'] : []),
            ]);

            return null;
        }
        $this->components->bulletList([
            "Add [{$page}::class] to the panel's pages().",
            "Everyone who may open the panel may open the page. Name a stricter ability in its ability() if they shouldn't.",
        ]);

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath(match (true) {
            (bool) $this->option('form') => 'page-form',
            (bool) $this->option('read-only') => 'page-read-only',
            $this->isCustom() => 'page-custom',
            (bool) $this->option('profile') => 'page-profile',
            (bool) $this->option('registration') => 'page-registration',
            default => 'page',
        });
    }

    protected function getNameInput(): string
    {
        return Str::finish(Str::studly(str_replace('/', '\\', $this->textArgument('name'))), 'Page');
    }

    protected function getDefaultNamespace($rootNamespace): string
    {
        return $this->inPanel($rootNamespace, 'Pages');
    }

    protected function buildClass($name): string
    {
        $component = Str::beforeLast(class_basename($name), 'Page');

        return strtr(parent::buildClass($name), [
            '{{ ability }}' => $this->panelAbility(),
            '{{ data }}' => class_basename($this->dataClass($name)),
            '{{ component }}' => $component,
            '{{ title }}' => Str::headline($component),
            '{{ user }}' => class_basename((string) $this->user()),
            '{{ userModel }}' => (string) $this->user(),
        ]);
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['name' => 'What should the page be named?'];
    }

    private function isCustom(): bool
    {
        return (bool) $this->option('custom');
    }

    private function hasData(): bool
    {
        return $this->option('form') || $this->option('read-only') || $this->isOfAccount();
    }

    private function isOfAccount(): bool
    {
        return $this->option('profile') || $this->option('registration');
    }

    /** @return class-string<Model>|null */
    private function user(): ?string
    {
        $guard = $this->panel()->guard ?? config('auth.defaults.guard');
        $provider = is_string($guard) ? config("auth.guards.{$guard}.provider") : null;
        $model = is_string($provider) ? config("auth.providers.{$provider}.model") : null;

        return is_string($model) && is_a($model, Model::class, true) ? $model : null;
    }

    private function dataClass(string $page): string
    {
        return Str::replaceEnd('Page', 'Data', $page);
    }
}
