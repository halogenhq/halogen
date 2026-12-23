<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Illuminate\Cache\RateLimiting\Limit;

/** @extends FormAction<Talk> */
final class Praise extends FormAction
{
    protected string $model = Talk::class;

    public function definition(Definition $action): Definition
    {
        return $action->requiresConfirmation()->rateLimit(Limit::perMinute(2));
    }

    public function handle(FormState $state, Columns $columns): ActionResult
    {
        abort_if($state->get($columns->title) === null, 422, 'Name the talk first.');
        $state->set($columns->review, "{$state->get($columns->title)} is fine")->set($columns->sponsor, 'Acme');

        return ActionResult::success($state->get($columns->sponsor) ?? 'No sponsor that you see.')->redirect('/agenda/talks');
    }
}
