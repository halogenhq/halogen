<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Halogen\Action\ActionResult;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;

/** @extends FormAction<Talk> */
final class Waive extends FormAction
{
    protected string $model = Talk::class;

    public function ability(): string
    {
        return 'pay';
    }

    public function handle(FormState $state, Columns $columns): ActionResult
    {
        $state->set($columns->fee, 1);

        return ActionResult::none()->openInNewTab();
    }
}
