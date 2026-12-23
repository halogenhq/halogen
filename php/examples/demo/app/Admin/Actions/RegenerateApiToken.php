<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\User;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Schema\Icon;
use Illuminate\Support\Str;

/**
 * Replaces a staff member's API token in the form, such as a departing writer's. The admin copies it there, and the save
 * writes it.
 *
 * @extends FormAction<User>
 */
final class RegenerateApiToken extends FormAction
{
    protected string $model = User::class;

    public function ability(): string
    {
        return 'manageApiTokens';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Regenerate'))
            ->pastLabel(__('Regenerated the API token'))
            ->icon(Icon::RefreshCw)
            ->iconButton()
            ->requiresConfirmation()
            ->modalHeading(__('Regenerate the API token'))
            ->modalDescription(__('Apps that use the current token stop working once you save.'));
    }

    public function handle(FormState $state, Columns $columns): ?ActionResult
    {
        $state->set($columns->api_token, Str::random(40));

        return null;
    }
}
