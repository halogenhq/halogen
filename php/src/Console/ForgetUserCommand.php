<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Accounts\PersonalData;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Console\Command;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

final class ForgetUserCommand extends Command
{
    use ReadsText;

    protected $signature = 'halogen:forget-user
    {id : The user\'s ID, as the users\' table holds it}
    {--panel= : The ID of a panel that the user logs in to, where the panels have users of several models}';

    protected $description = 'Erase a user from the tables that the panels keep, before you delete them';

    public function handle(Panels $panels, PersonalData $data): int
    {
        $id = $this->textOption('panel');
        $named = array_filter($panels->all(), fn (PanelDefinition $panel): bool => $id === null || $panel->id === $id);
        $models = array_values(array_unique(array_filter(array_map(fn (PanelDefinition $panel): ?string => $panel->userModel(), $named))));
        if (count($models) !== 1) {
            $this->components->error(match (true) {
                $named === [] && $id !== null => "No panel has the ID [{$id}].",
                $models === [] => 'No panel has users of a model.',
                default => 'The panels '.implode(', ', array_map(fn (PanelDefinition $panel): string => "[{$panel->id}]", $named))." don't share their users: name one that the user logs in to with --panel.",
            });

            return self::FAILURE;
        }
        $user = $this->argument('id');
        try {
            $forgotten = is_a($models[0], Model::class, true) && (is_string($user) || is_int($user)) ? $data->forget($models[0], $user) : [];
        } catch (InvalidArgumentException $refused) {
            $this->components->error($refused->getMessage());

            return self::FAILURE;
        }
        foreach ($forgotten as $store => $rows) {
            $this->components->twoColumnDetail($store, (string) $rows);
        }
        $this->components->info("The user is erased from the panels' tables. Entries about them in the activity log, names in text and your own tables are yours to check.");

        return self::SUCCESS;
    }
}
