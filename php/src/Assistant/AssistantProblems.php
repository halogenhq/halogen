<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Http\ResourceActions;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model as EloquentModel;
use Illuminate\Support\Facades\Schema;
use Laravel\Ai\AiManager;

/**
 * @internal
 */
final class AssistantProblems
{
    /**
     * @param  array<\Halogen\Resource<EloquentModel>>  $resources
     * @return list<string>
     */
    public static function of(PanelDefinition $panel, array $resources, ResourceActions $actions): array
    {
        $assistant = $panel->assistant;
        if ($assistant === null) {
            return [];
        }
        if (! class_exists(AiManager::class)) {
            return ['assistant() needs Laravel AI: run `composer require laravel/ai`.'];
        }
        $problems = [];
        $pages = PanelResources::pagesOf($resources);
        foreach ($assistant->actions as $class) {
            $places = count(array_filter($pages, fn (Resource $page): bool => $actions->opened($page, $class) !== null));
            if ($places !== 1) {
                $problems[] = "assistant(): {$class} is on ".($places === 0 ? 'no page of the panel and not in its user menu.' : "{$places} pages of the panel, and a call can't say which.");
            }
        }
        if ($assistant->provider !== null && $assistant->providerUsing === null) {
            $provider = ProviderSource::named($assistant->provider);
            $name = is_string($assistant->provider) ? $assistant->provider : $assistant->provider->value;
            $problem = $provider === null ? 'config/ai.php has no text provider of that name.' : Model\Model::problem($provider);
            if ($problem !== null) {
                $problems[] = "assistant(): the provider [{$name}] can't answer: {$problem}";
            }
        }

        return $problems;
    }

    /** @return list<string> */
    public static function migrated(PanelDefinition $panel): array
    {
        $connection = Schema::connection((new Conversation)->getConnectionName());

        return $panel->assistant === null || $connection->hasTable((new Conversation)->getTable()) && $connection->hasTable((new ConversationMessage)->getTable()) && $connection->hasTable('halogen_conversation_tokens') ? [] : [
            'The assistant keeps its conversations in tables that the database lacks: run `php artisan vendor:publish --tag=halogen-assistant-migrations`, then `php artisan migrate`.',
        ];
    }
}
