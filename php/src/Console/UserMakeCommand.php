<?php

declare(strict_types=1);

namespace Halogen\Console;

use BackedEnum;
use Halogen\Ai\ServerAddress;
use Halogen\Http\Answers;
use Halogen\Http\PanelAccess;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Support\Name;
use Illuminate\Console\Command;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Validation\Factory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Hash;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Rules\Password;

use function Laravel\Prompts\confirm;
use function Laravel\Prompts\password;
use function Laravel\Prompts\select;
use function Laravel\Prompts\text;

final class UserMakeCommand extends Command
{
    use ReadsText;

    protected $signature = 'make:halogen-user
    {--panel= : The ID of the panel that the user logs in to. Any panel, unless set}
    {--name= : The user\'s name}
    {--email= : The email address that the user logs in with}
    {--password= : The user\'s password, which stays in your shell\'s history. Leave it out to be asked for it}
    {--set=* : Another column and its value, such as role=admin}
    {--verified : Mark the email address as verified}
    {--force : Create the user even if no panel lets them in}';

    protected $description = 'Create a user who logs in to a panel';

    public function handle(Panels $panels, Answers $answers, Factory $validator): int
    {
        $id = $this->textOption('panel');
        $panels = $id !== null ? [$panels->get($id)] : $panels->all();
        if ($panels === []) {
            $this->components->error('The application has no panel: create one with [php artisan halogen:install].');

            return self::FAILURE;
        }
        $user = $this->user($panels[0]);
        if ($user === null) {
            return self::FAILURE;
        }
        if (! $user->getConnection()->getSchemaBuilder()->hasTable($user->getTable())) {
            $this->components->error("The database has no [{$user->getTable()}] table. Run [php artisan migrate] first.");

            return self::FAILURE;
        }
        // Another guard's panel takes other users.
        $panels = array_filter($panels, fn (PanelDefinition $panel): bool => $this->user($panel)?->getTable() === $user->getTable());

        $values = $this->values($user, $panels[0]->accounts->loginField, $validator);
        if ($values === null) {
            return self::FAILURE;
        }
        try {
            $panel = $user->getConnection()->transaction(function () use ($user, $values, $panels, $answers): ?PanelDefinition {
                $user->forceFill($values)->saveOrFail();
                // The ability may read a default that only the database knows.
                $user->refresh();
                $panel = $user instanceof Authenticatable
                    ? array_find($panels, fn (PanelDefinition $panel): bool => (new PanelAccess($panel, $answers))->admits($user))
                    : null;
                if ($panel === null && ! $this->option('force')) {
                    throw new UserRefused;
                }

                return $panel;
            });
        } catch (UserRefused) {
            $this->components->error('No panel lets this user in, so none was created. The ability that a panel\'s accessFor() names decides. Give the columns that it reads with --set, such as --set=role=admin, or create the user anyway with --force.');

            return self::FAILURE;
        }
        $this->components->info("User [{$this->text($values['email'])}] created.");
        if ($panel !== null) {
            $this->line('  Log in at '.ServerAddress::opened($panel->path, $panel->serving->domain));
            $this->newLine();
        }

        return self::SUCCESS;
    }

    private function user(PanelDefinition $panel): ?Model
    {
        $class = $panel->userModel();
        if ($class === null || ! is_a($class, Model::class, true)) {
            $this->components->error("The [{$panel->guard}] guard of the [{$panel->id}] panel has no Eloquent model, which this command creates a user with.");

            return null;
        }

        return new $class;
    }

    /** @return array<string, mixed>|null */
    private function values(Model $user, string $login, Factory $validator): ?array
    {
        $columns = $user->getConnection()->getSchemaBuilder()->getColumnListing($user->getTable());
        $given = $this->given($columns);
        if ($given === null) {
            return null;
        }
        $rules = [
            ...(in_array('name', $columns, true) ? ['name' => ['required', 'string', 'max:255']] : []),
            'email' => ['required', 'string', 'email', 'max:255', Rule::unique($user::class, 'email')],
            ...($login === 'email' ? [] : [$login => ['required', 'string', 'max:255', Rule::unique($user::class, $login)]]),
            'password' => ['required', 'string', Password::default()],
        ];
        if ($this->textOption('password') !== null) {
            $this->components->warn('Your shell keeps --password in its history, and a process list shows it while the command runs. Leave it out to be asked for it.');
        }

        $values = array_intersect_key(['name' => $this->textOption('name'), 'email' => $this->textOption('email'), 'password' => $this->textOption('password'), ...(in_array($login, ['name', 'email'], true) ? [] : [$login => $given[$login] ?? null])], $rules);
        if ($this->input->isInteractive()) {
            foreach (array_keys(array_filter($values, fn (mixed $value): bool => $value === null)) as $name) {
                $label = 'What is the user\'s '.($name === 'email' ? 'email address' : str_replace('_', ' ', $name)).'?';
                $check = fn (string $value): ?string => $validator->make([$name => $value], array_intersect_key($rules, [$name => true]))->errors()->first($name) ?: null;
                $values[$name] = $name === 'password' ? password($label, required: true, validate: $check) : text($label, required: true, validate: $check);
            }
            $given += $this->access($user, array_diff($columns, array_keys($given)));
        }
        $checked = $validator->make($values, $rules);
        if ($checked->fails()) {
            foreach ($checked->errors()->all() as $message) {
                $this->components->error($this->text($message));
            }

            return null;
        }
        if (! $user->hasCast('password', 'hashed')) {
            $values['password'] = Hash::make($this->text($values['password']));
        }

        return [...$given, ...$values, ...($this->option('verified') ? ['email_verified_at' => now()] : [])];
    }

    /**
     * What `--set` says.
     *
     * @param  list<string>  $columns
     * @return array<string, mixed>|null
     */
    private function given(array $columns): ?array
    {
        $given = [];
        foreach ((array) $this->option('set') as $pair) {
            [$column, $value] = [...explode('=', $this->text($pair), 2), null];
            if ($value === null || ! in_array($column, $columns, true) || in_array($column, ['name', 'email', 'password'], true)) {
                $this->components->error("--set takes a column of the users' table and its value, such as role=admin, and not [{$column}].");

                return null;
            }
            $given[$column] = ['true' => true, 'false' => false][$value] ?? $value;
        }

        return $given;
    }

    /**
     * The columns that an ability usually reads: a role, which the model casts to an enum, and a flag such as `is_admin`.
     *
     * @param  array<string>  $columns
     * @return array<string, mixed>
     */
    private function access(Model $user, array $columns): array
    {
        $access = [];
        foreach ($columns as $column) {
            $cast = $user->getCasts()[$column] ?? '';
            $label = (new Name($column))->modelLabel();
            if (is_a($cast, BackedEnum::class, true)) {
                $access[$column] = select("What is the user's {$label}?", array_column($cast::cases(), 'name', 'value'));
            } elseif (str_starts_with($column, 'is_') && in_array($cast, ['bool', 'boolean'], true)) {
                $access[$column] = confirm('Is the user '.substr($label, strlen('is ')).'?', default: false);
            }
        }

        return $access;
    }

    private function text(mixed $value): string
    {
        return is_scalar($value) ? (string) $value : '';
    }
}
