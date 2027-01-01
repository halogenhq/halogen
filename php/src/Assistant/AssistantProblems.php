<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Http\ResourceActions;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Screens\StoredScreen;
use Illuminate\Database\Eloquent\Model as EloquentModel;
use Illuminate\Support\Facades\Gate;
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
            return $panel->keepsScreens ? ['screens() keeps what the assistant shows: add `assistant()`, or drop it.'] : [];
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
        foreach (array_filter([$assistant->ability, $assistant->shareAbility]) as $ability) {
            if (! Gate::has($ability)) {
                $problems[] = "assistant() asks for the ability [{$ability}], which no gate has. Define it with `Gate::define()`.";
            }
        }
        if ($assistant->shareAbility !== null && ! $panel->keepsScreens) {
            $problems[] = 'assistant(): shareScreensFor() shares saved screens: add `screens()` to the panel, or drop it.';
        }
        array_push($problems, ...self::ofWidgets($assistant));
        $problem = self::ofProvider($assistant);

        return $problem === null || self::lacksKey($assistant) ? $problems : [...$problems, $problem];
    }

    /** What the environment leaves out, without which the panel shows no assistant. */
    public static function unconfigured(PanelDefinition $panel): ?string
    {
        return $panel->assistant !== null && self::lacksKey($panel->assistant) ? self::ofProvider($panel->assistant).', so nobody sees it.' : null;
    }

    private static function ofProvider(Assistant $assistant): ?string
    {
        if ($assistant->provider === null || $assistant->providerUsing !== null) {
            return null;
        }
        $provider = ProviderSource::named($assistant->provider);
        $name = is_string($assistant->provider) ? $assistant->provider : $assistant->provider->value;
        $problem = $provider === null ? 'config/ai.php has no text provider of that name' : Model\Model::problem($provider);

        return $problem === null ? null : "assistant(): the provider [{$name}] can't answer: {$problem}";
    }

    private static function lacksKey(Assistant $assistant): bool
    {
        $provider = $assistant->provider === null || $assistant->providerUsing !== null ? null : ProviderSource::named($assistant->provider);

        return $provider !== null && Model\Model::lacksKey($provider);
    }

    /** @return list<string> */
    private static function ofWidgets(Assistant $assistant): array
    {
        $problems = $placed = [];
        foreach ($assistant->widgets as $offered) {
            [$name, $class, $ability] = [$offered->name(), $offered->placed->widget, $offered->placed->ability];
            if (preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', $name) !== 1) {
                $problems[] = "assistant(): {$class} has the name [{$name}], which isn't in kebab case.";
            }
            if (isset($placed[$name])) {
                $problems[] = "assistant(): {$placed[$name]} and {$class} are both [{$name}], by which a screen shows them. Drop one, or give it a `name()` of its own.";
            }
            $placed[$name] = $class;
            $policy = $offered->placed->abilityModel === null ? null : Gate::getPolicyFor($offered->placed->abilityModel);
            if ($ability !== null && ! Gate::has($ability) && ! (is_object($policy) && is_callable([$policy, $ability]))) {
                $problems[] = "assistant(): {$class} asks for the ability [{$ability}], which no gate has. Define it with `Gate::define()`.";
            }
        }

        return $problems;
    }

    /** @return list<string> */
    public static function migrated(PanelDefinition $panel): array
    {
        $connection = Schema::connection((new Conversation)->getConnectionName());

        return $panel->assistant === null || $connection->hasTable((new Conversation)->getTable()) && $connection->hasTable((new ConversationMessage)->getTable()) && $connection->hasTable('halogen_conversation_tokens') && (! $panel->keepsScreens || $connection->hasTable((new StoredScreen)->getTable())) ? [] : [
            'The assistant keeps its conversations in tables that the database lacks: run `php artisan vendor:publish --tag=halogen-assistant-migrations`, then `php artisan migrate`.',
        ];
    }
}
