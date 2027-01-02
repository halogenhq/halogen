<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Auth\User;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Str;

/** The tables whose rows belong to the users of a panel. */
enum UserTable: string
{
    case SavedViews = 'halogen_saved_views';
    case DashboardLayouts = 'halogen_dashboard_layouts';
    case Conversations = 'halogen_conversations';
    case ConversationTokens = 'halogen_conversation_tokens';
    case Screens = 'halogen_screens';
    case DiscussionMutes = 'halogen_discussion_mutes';
    case Discussions = 'halogen_discussion_messages';

    /** Whom the table's migration points `user_id` at: the users of the first panel that keeps rows there. */
    public function userModel(): Model
    {
        $panels = app(Panels::class)->all();
        $panel = array_find($panels, $this->isKeptBy(...)) ?? $panels[0] ?? null;
        $provider = $panel?->userProvider() ?? config()->string('auth.guards.'.config()->string('auth.defaults.guard').'.provider');
        $class = config("auth.providers.{$provider}.model");
        if (is_string($class) && is_a($class, Model::class, true)) {
            return new $class;
        }
        $table = config("auth.providers.{$provider}.table");

        return (new User)->setTable(is_string($table) ? $table : 'users');
    }

    /**
     * @return list<string> The foreign keys that refuse the panel's users.
     *
     * @internal
     */
    public static function problems(PanelDefinition $panel): array
    {
        $class = $panel->userModel();
        if ($class === null || ! is_a($class, Model::class, true)) {
            return [];
        }
        $users = Str::afterLast((new $class)->getTable(), '.');
        $prefixed = Schema::getConnection()->getTablePrefix().$users;
        $problems = [];
        foreach (self::cases() as $table) {
            if (! $table->isKeptBy($panel) || ! Schema::hasTable($table->value)) {
                continue;
            }
            /** @var list<array{name: string|null, columns: list<string>, foreign_table: string}> $keys */
            $keys = Schema::getForeignKeys($table->value);
            foreach ($keys as ['name' => $name, 'columns' => $columns, 'foreign_table' => $other]) {
                if ($columns === ['user_id'] && strcasecmp($other, $prefixed) !== 0) {
                    // A renamed table keeps the name of its key, which SQLite never has.
                    $key = $name === null ? "['user_id']" : "'{$name}'";
                    $problems[] = "The [{$panel->id}] panel keeps its users in [{$users}], and [{$table->value}.user_id] is a foreign key of [{$other}], which refuses them: drop it in a migration, with `\$table->dropForeign({$key})`.";
                }
            }
        }

        return $problems;
    }

    /** @internal */
    public function holds(): string
    {
        return match ($this) {
            self::SavedViews => 'saved views',
            self::DashboardLayouts => 'dashboard layouts',
            self::Conversations => 'conversations with the assistant',
            self::ConversationTokens => 'token counts of the assistant',
            self::Screens => 'saved screens',
            self::DiscussionMutes => 'muted discussions',
            self::Discussions => 'discussion messages',
        };
    }

    /** @internal */
    public function isKeptBy(PanelDefinition $panel): bool
    {
        return match ($this) {
            self::SavedViews => $panel->savesViews,
            self::DashboardLayouts => $panel->keepsDashboardLayouts,
            self::Conversations, self::ConversationTokens => $panel->assistant !== null,
            self::Screens => $panel->keepsScreens,
            self::DiscussionMutes => $panel->collaboration->keepsMutes,
            self::Discussions => $panel->collaboration->discussions !== null,
        };
    }
}
