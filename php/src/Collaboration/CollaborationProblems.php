<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Discussions\DiscussionUsers;
use Halogen\Discussions\Messages;
use Halogen\Form\Field;
use Halogen\Form\RichEditor;
use Halogen\Http\PageResource;
use Halogen\PanelDefinition;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Schema;

/**
 * What keeps people from working together on the panel's records.
 *
 * @internal
 */
final class CollaborationProblems
{
    /** @return list<string> The tables that the panel needs and the database lacks. */
    public static function migrated(PanelDefinition $panel): array
    {
        $needed = array_filter([
            Messages::TABLE => $panel->collaboration->discussions === null ? null : 'discussions',
            Drafts::TABLE => $panel->collaboration->keepsDrafts ? 'collaboration' : null,
        ]);
        $problems = [];
        foreach ($needed as $table => $kept) {
            if (! Schema::hasTable($table)) {
                $problems[] = "The database has no table [{$table}]: run `php artisan vendor:publish --tag=halogen-{$kept}-migrations`, then `php artisan migrate`.";
            }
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
        foreach ($resources as $class => $resource) {
            if ($resource->lens() !== null) {
                continue;
            }
            $of = $resource instanceof PageResource ? $resource->declaredClass() : $class;
            if ($resource->hasDiscussions() && $panel->collaboration->discussions === null) {
                $problems[] = "{$of} has discussions, which the panel keeps nowhere: add discussions() to the [{$panel->id}] panel.";
            }
            if ($resource->hasDiscussions() && $resource->parentResource() !== null) {
                $problems[] = "{$of} is under another resource, and only one that isn't has discussions. Let the records of ".$resource->parentResource()::class.' have them.';
            }
            if (! $panel->collaboration->keepsDrafts && ! $resource instanceof PageResource) {
                foreach (array_filter($resource->resolveForm()->fields, fn (Field $field): bool => $field instanceof RichEditor && $field->isShared()) as $field) {
                    $problems[] = "{$of}: RichEditor [{$field->name()}] is collaborative, and the panel keeps no drafts: add collaborationDrafts() to the [{$panel->id}] panel.";
                }
            }
        }

        return $problems;
    }
}
