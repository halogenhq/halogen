<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RecordFormPage;
use Halogen\RecordPage;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

final class PageMakeCommand extends GeneratorCommand
{
    use NamesModel;
    use WritesComponents;

    private const array KINDS = ['form', 'read-only', 'custom', 'profile', 'registration', 'tenant-registration', 'tenant-profile'];

    protected $signature = 'make:halogen-page
    {name : The page, such as Settings}
    {--form : Fill a form that the user saves}
    {--read-only : Show what the page reads, with nothing to save}
    {--custom : Draw the page in a component of your own}
    {--element : With --custom, write the component as a custom element, which imports no framework}
    {--record= : Write a page of one record of the model, such as Order, which --form lets the user save}
    {--profile : Write the page of the user\'s own account}
    {--registration : Write the page where a guest creates an account}
    {--tenant-registration : Write the page where a user opens a tenant}
    {--tenant-profile : Write the page where a user edits the open tenant}
    {--model= : The tenant that the page is about, unless the panel has it}
    {--panel=admin : The ID of the panel whose directory the page goes to}
    {--f|force : Replace the page if it exists}';

    protected $description = 'Create a page of a panel';

    protected $type = 'Page';

    /** @var class-string<Model>|null */
    private ?string $tenant = null;

    private ?Model $record = null;

    public function handle(): ?bool
    {
        $kinds = array_values(array_map(fn (string $kind): string => "--{$kind}", array_filter(self::KINDS, fn (string $kind): bool => (bool) $this->option($kind))));
        if (count($kinds) > 1) {
            $this->components->error('A page is of one kind: pass one of '.implode(' and ', $kinds).'.');

            return false;
        }
        if ($this->option('element') && $kinds !== ['--custom']) {
            $this->components->error('--element writes the component of a custom page: pass --custom.');

            return false;
        }
        if (is_string($this->option('record'))) {
            $other = implode(array_diff($kinds, ['--form', '--read-only']));
            if ($other !== '') {
                $this->components->error("--record writes a page of a record, which {$other} isn't: pass --form or neither.");

                return false;
            }
            $this->record = $this->modelOf($this->option('record'));
            if ($this->record === null) {
                return false;
            }
        }
        if ($this->isOfAccount() && $this->user() === null) {
            $this->components->error('The panel\'s guard has no Eloquent user: write the page yourself.');

            return false;
        }
        if ($this->isOfTenant() && ! $this->findsTenant()) {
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
            $contents = $this->files->get($this->stubPath(match (true) {
                $this->isOfAccount() => 'page-account-data',
                (bool) $this->option('tenant-registration') => 'page-tenant-registration-data',
                (bool) $this->option('tenant-profile') => 'page-tenant-profile-data',
                default => 'page-data',
            }));
            $this->files->put($this->getPath($data), $this->replaceNamespace($contents, $data)->replaceClass($contents, $data));
        }
        if ($this->isCustom()) {
            $this->writeComponent($name, 'page');
        }
        if ($this->record !== null) {
            $resource = class_basename($this->record).'Resource';
            $this->components->bulletList([
                "Add [SubNavigationPage::page({$name}Page::class)] to the recordSubNavigation() of {$resource}.",
                "Everyone who may view the record may open the page. Name a stricter ability in its ability() if they shouldn't.",
            ]);

            return null;
        }
        if ($this->isOfAccount()) {
            $this->components->bulletList([
                $this->option('profile') ? "Call profile({$name}Page::class) on the panel." : "Call registration({$name}Page::class) on the panel.",
                ...($this->option('registration') ? ['Whoever registers opens the panel only where its ability lets them.'] : []),
            ]);

            return null;
        }
        if ($this->isOfTenant()) {
            $isRegistration = (bool) $this->option('tenant-registration');
            $this->components->bulletList([
                $isRegistration ? "Call tenantRegistration({$name}Page::class) on the panel." : "Call tenantProfile({$name}Page::class) on the panel.",
                sprintf('Define the ability [%s-%s] with Laravel\'s gate. Nobody opens the page before you do.', $isRegistration ? 'create' : 'update', $this->tenantSlug()),
                ...($isRegistration ? [sprintf('The page adds the user to what they open through [%s::users()].', class_basename((string) $this->tenant))] : []),
            ]);

            return null;
        }
        $this->components->bulletList([
            ...($this->isDiscovered($this->getPath($page)) ? [] : ["Add [{$page}::class] to the panel's pages()."]),
            "Everyone who may open the panel may open the page. Name a stricter ability in its ability() if they shouldn't.",
        ]);

        return null;
    }

    protected function getStub(): string
    {
        return $this->stubPath(match (true) {
            $this->record !== null => $this->option('form') ? 'page-record-form' : 'page-record',
            (bool) $this->option('form') => 'page-form',
            (bool) $this->option('read-only') => 'page-read-only',
            $this->isCustom() => 'page-custom',
            (bool) $this->option('profile') => 'page-profile',
            (bool) $this->option('registration') => 'page-registration',
            (bool) $this->option('tenant-registration') => 'page-tenant-registration',
            (bool) $this->option('tenant-profile') => 'page-tenant-profile',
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
        $isSaved = (bool) $this->option('form');
        [$model, $imports] = $this->record === null ? ['', ''] : $this->importing($name, $this->record, [Columns::class, Form::class, ...($isSaved ? [TextInput::class, RecordFormPage::class] : [TextEntry::class, RecordPage::class])]);

        return strtr(parent::buildClass($name), [
            '{{ ability }}' => $this->panelAbility(),
            '{{ imports }}' => $imports,
            '{{ model }}' => $model,
            '{{ record }}' => Str::camel(class_basename($this->record ?? '')),
            '{{ data }}' => class_basename($this->dataClass($name)),
            '{{ component }}' => $component,
            '{{ title }}' => Str::headline($component),
            '{{ user }}' => class_basename((string) $this->user()),
            '{{ userModel }}' => (string) $this->user(),
            '{{ tenant }}' => class_basename((string) $this->tenant),
            '{{ tenantModel }}' => (string) $this->tenant,
            '{{ tenantSlug }}' => $this->tenantSlug(),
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
        return $this->record !== null || $this->option('form') || $this->option('read-only') || $this->isOfAccount() || $this->isOfTenant();
    }

    private function isOfAccount(): bool
    {
        return $this->option('profile') || $this->option('registration');
    }

    private function isOfTenant(): bool
    {
        return $this->option('tenant-registration') || $this->option('tenant-profile');
    }

    private function findsTenant(): bool
    {
        $named = $this->option('model');
        $this->tenant = is_string($named) ? $this->tenantNamed($named) : $this->panel()?->tenant;
        if ($this->tenant === null && ! is_string($named)) {
            $this->components->error("The panel [{$this->panelId()}] has no tenant: name its model with --model.");
        }

        return $this->tenant !== null;
    }

    /** @return class-string<Model>|null */
    private function tenantNamed(string $name): ?string
    {
        $model = $this->modelOf($name);

        return $model === null ? null : $model::class;
    }

    private function tenantSlug(): string
    {
        return Str::kebab(class_basename((string) $this->tenant));
    }

    private function dataClass(string $page): string
    {
        return Str::replaceEnd('Page', 'Data', $page);
    }
}
