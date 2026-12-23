<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Closure;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Action\ResourceAction;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Illuminate\Contracts\Auth\Authenticatable;
use InvalidArgumentException;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Enums\Lab;

/**
 * A panel's assistant: the model that answers, what it may do beyond the resources' `ai()`, and what a user may spend.
 * It acts as the signed-in user, and asks them before each write.
 */
final class Assistant
{
    private const int MOST_SUGGESTIONS = 4;

    private const int MOST_STEPS = 50;

    /** @internal */
    public private(set) Lab|string|null $provider = null;

    /** @internal */
    public private(set) ?string $model = null;

    /** @internal */
    public private(set) ?Closure $providerUsing = null;

    /** @internal */
    public private(set) ?string $ability = null;

    /** @internal */
    public private(set) ?string $description = null;

    /** @internal */
    public private(set) ?string $instructions = null;

    /**
     * @internal
     *
     * @var list<string>
     */
    public private(set) array $suggestions = [];

    /** Takes the user. */
    private ?Closure $suggestionsUsing = null;

    /** @internal */
    public private(set) string $keyBindings = 'mod+j';

    /**
     * @internal
     *
     * @var list<class-string<ResourceAction<*, *>>>
     */
    public private(set) array $actions = [];

    /** @internal */
    public private(set) ?string $shareAbility = null;

    /**
     * @internal
     *
     * @var list<OfferedWidget<*>>
     */
    public private(set) array $widgets = [];

    /** @internal */
    public private(set) int $rateLimit = 10;

    /** @internal */
    public private(set) ?int $dailyTokenBudget = 1_000_000;

    /** @internal */
    public private(set) int $maxSteps = 10;

    /** @internal In days. */
    public private(set) ?int $retention = 90;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /**
     * Which of the application's `config/ai.php` answers: one with the driver `anthropic`, `openai` or `openai-compatible`,
     * or a driver of the application's own. Without one the assistant is off, so an environment turns it on.
     *
     * @param  string|null  $model  The provider's default text model, unless set.
     */
    public function provider(Lab|string|null $name, ?string $model = null): self
    {
        $this->provider = $name === '' ? null : $name;
        $this->model = $model === '' ? null : $model;

        return $this;
    }

    /**
     * The provider for each user, such as one with their tenant's own key from `Ai::build()`. Null turns the assistant off
     * for them.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser): (TextProvider|null)  $provider
     */
    public function providerUsing(Closure $provider): self
    {
        $this->providerUsing = $provider;

        return $this;
    }

    /** Shows the assistant to those whom the ability lets in. */
    public function visibleFor(string $ability): self
    {
        $this->ability = $ability;

        return $this;
    }

    /** What a new conversation says above its suggestions. */
    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    /** What the model reads after Halogen's own instructions. It widens nothing that a call may do. */
    public function instructions(string $instructions): self
    {
        $this->instructions = $instructions;

        return $this;
    }

    /** Questions that start a conversation, four at most. */
    public function suggestions(string $question, string ...$others): self
    {
        $this->suggestions = self::few([$question, ...array_values($others)]);

        return $this;
    }

    /**
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser): list<string>  $suggestions  The first four show.
     */
    public function suggestionsUsing(Closure $suggestions): self
    {
        $this->suggestionsUsing = $suggestions;

        return $this;
    }

    /** What opens the assistant, such as `mod+j`. */
    public function keyBindings(string $keys): self
    {
        $this->keyBindings = $keys;

        return $this;
    }

    /**
     * Opens an action that one of the panel's pages or the user menu has.
     *
     * @param  class-string<PageAction<*>>  $action
     */
    public function action(string $action): self
    {
        $this->actions[] = $action;

        return $this;
    }

    /**
     * Offers a widget to the screens that the assistant composes, by its name.
     *
     * @template TFilters of Input
     *
     * @param  class-string<Widget<TFilters>>|Placement<TFilters>  $widget
     * @param  class-string<TFilters>|null  $filters  What the model fills in, where the widget reads any.
     */
    public function widget(string|Placement $widget, ?string $filters = null): self
    {
        $this->widgets[] = new OfferedWidget(is_string($widget) ? new Placement($widget) : $widget, $filters ?? NoFilters::class);

        return $this;
    }

    /**
     * Lets those whom the ability allows share the screens that they saved with everyone who may open the assistant. Nobody
     * does unless set.
     */
    public function shareScreensFor(string $ability): self
    {
        $this->shareAbility = $ability;

        return $this;
    }

    /** How many messages and answers to proposals a user sends in a minute. */
    public function rateLimit(int $perMinute): self
    {
        $this->rateLimit = $perMinute > 0 ? $perMinute : throw new InvalidArgumentException('A limit of messages a minute is at least 1.');

        return $this;
    }

    /** How many tokens the answers to a user may take in a day of the panel's timezone. */
    public function dailyTokenBudget(int $tokens): self
    {
        $this->dailyTokenBudget = $tokens > 0 ? $tokens : throw new InvalidArgumentException('A day\'s budget is at least 1 token. Without one, call withoutDailyTokenBudget().');

        return $this;
    }

    public function withoutDailyTokenBudget(): self
    {
        $this->dailyTokenBudget = null;

        return $this;
    }

    /** How many times one answer asks the model, up to 50. */
    public function maxSteps(int $steps): self
    {
        $this->maxSteps = $steps >= 1 && $steps <= self::MOST_STEPS ? $steps : throw new InvalidArgumentException('An answer takes from 1 to '.self::MOST_STEPS.' steps.');

        return $this;
    }

    /** Has `halogen:prune` delete the conversations whose last message is older than this. */
    public function retention(int $days): self
    {
        $this->retention = $days > 0 ? $days : throw new InvalidArgumentException('retention() takes a day or more.');

        return $this;
    }

    public function withoutRetention(): self
    {
        $this->retention = null;

        return $this;
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function suggestionsFor(Authenticatable $user): array
    {
        if ($this->suggestionsUsing === null) {
            return $this->suggestions;
        }
        /** @var list<string> $suggestions */
        $suggestions = ($this->suggestionsUsing)($user);

        return array_slice($suggestions, 0, self::MOST_SUGGESTIONS);
    }

    /**
     * @param  list<string>  $suggestions
     * @return list<string>
     */
    private static function few(array $suggestions): array
    {
        return count($suggestions) <= self::MOST_SUGGESTIONS ? $suggestions : throw new InvalidArgumentException('A new conversation suggests '.self::MOST_SUGGESTIONS.' questions at most.');
    }
}
