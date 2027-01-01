<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/**
 * Takes the team's text of a language away, so that the default goes out.
 *
 * @extends Action<LanguageText>
 */
final class ResetText extends Action
{
    public function __construct(private readonly EmailTexts $plugin, private readonly StoredTexts $texts) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Reset to default'))
            ->pastLabel(__('Reset to default'))
            ->icon(Icon::RotateCcw)
            ->requiresConfirmation()
            ->modalDescription(__('The default text goes out from the next email, and this one is gone.'))
            ->visibleUsing(fn (LanguageText $text): bool => $text->state !== TextState::Default);
    }

    public function handle(LanguageText $text): ActionResult
    {
        if ($text->own !== null) {
            $this->texts->reset($this->plugin->scope(), $text->own);
        }

        return ActionResult::success(__('The default text goes out again.'));
    }
}
