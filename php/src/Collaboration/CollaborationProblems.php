<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Console\InstallCommand;
use Halogen\Discussions\DiscussionFieldProblems;
use Halogen\Discussions\DiscussionUsers;
use Halogen\Discussions\Messages;
use Halogen\Discussions\Mutes;
use Halogen\Form\Field;
use Halogen\Form\RichEditor;
use Halogen\Http\PageResource;
use Halogen\PanelDefinition;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Schema;

/**
 * What keeps people from working together on the panel's records.
 *
 * @internal
 */
final class CollaborationProblems
{
    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @return list<string> The tables and the columns that the panel needs and the database lacks.
     */
    public static function migrated(PanelDefinition $panel, array $resources): array
    {
        $needed = array_filter([
            Messages::TABLE => $panel->collaboration->discussions === null ? null : 'discussions',
            Mutes::TABLE => $panel->collaboration->keepsMutes ? 'discussions' : null,
            Drafts::TABLE => $panel->collaboration->keepsDrafts ? 'collaboration' : null,
        ]);
        $problems = [];
        foreach ($needed as $table => $kept) {
            if (! Schema::hasTable($table)) {
                $problems[] = "The database has no table [{$table}]: ".InstallCommand::publishing($panel, $kept);
            }
        }

        $isAsked = $panel->collaboration->discussions !== null && array_any($resources, fn (Resource $resource): bool => $resource->resolveAi()->discussionFields !== null);
        if ($isAsked && Schema::hasTable(Messages::TABLE) && ! Schema::hasColumns(Messages::TABLE, Messages::ANSWER_COLUMNS)) {
            $problems[] = 'The assistant answers in discussions, and the table ['.Messages::TABLE.'] has no columns for its answers: add `$table->ulid(\'answers_id\')->nullable()`, `$table->string(\'answer_status\', 16)->nullable()` and `$table->json(\'answer_read\')->nullable()` in a migration.';
        }

        return $problems;
    }

    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources  With the pages.
     * @return list<string>
     */
    public static function of(PanelDefinition $panel, array $resources): array
    {
        $problems = [];
        if ($panel->collaboration->discussions !== null && ! $panel->notifications->isStored) {
            $problems[] = "discussions() tells a user of a message under the bell: add databaseNotifications() to the [{$panel->id}] panel.";
        }
        if ($panel->collaboration->discussions !== null && DiscussionUsers::modelOf($panel) === null) {
            $problems[] = "discussions() needs users that are Eloquent models, and the guard [{$panel->guard}] of the [{$panel->id}] panel has none.";
        }
        if ($panel->collaboration->discussionMail !== [] && $panel->collaboration->discussions === null) {
            $problems[] = "discussionMail() emails what a discussion tells: add discussions() to the [{$panel->id}] panel.";
        }
        if ($panel->collaboration->keepsMutes && $panel->collaboration->discussions === null) {
            $problems[] = "discussionMutes() keeps what users mute in the discussions: add discussions() to the [{$panel->id}] panel.";
        }
        foreach ($resources as $class => $resource) {
            if ($resource->lens() !== null) {
                continue;
            }
            $of = $resource instanceof PageResource ? $resource->declaredClass() : $class;
            if ($resource->hasDiscussions() && $panel->collaboration->discussions === null) {
                $problems[] = "{$of} has discussions, which the panel keeps nowhere: add discussions() to the [{$panel->id}] panel.";
            }
            array_push($problems, ...array_map(fn (string $problem): string => "{$of} {$problem}", DiscussionFieldProblems::of($panel, $resource)));
            if ($resource->hasDiscussions() && $resource->parentResource() !== null) {
                $problems[] = "{$of} is under another resource, and only one that isn't has discussions. Let the records of ".$resource->parentResource()::class.' have them.';
            }
            $lacks = array_keys(array_filter([
                'and the panel keeps no drafts: add collaborationDrafts()' => ! $panel->collaboration->keepsDrafts,
                'which its editors share over a broadcast: add broadcasting()' => $panel->renderer !== null && ! $panel->isBroadcasting,
            ]));
            if ($lacks !== [] && ! $resource instanceof PageResource) {
                foreach (array_filter($resource->resolveForm()->fields, fn (Field $field): bool => $field instanceof RichEditor && $field->isShared()) as $field) {
                    array_push($problems, ...array_map(fn (string $lack): string => "{$of}: RichEditor [{$field->name()}] is collaborative, {$lack} to the [{$panel->id}] panel.", $lacks));
                }
            }
        }

        return $problems;
    }
}
