<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;

/** @extends FormAction<Talk> */
final class Thank extends FormAction
{
    protected string $model = Talk::class;

    public function handle(FormState $state, Columns $columns): null
    {
        $state->set($columns->title, 'Thanks');

        return null;
    }
}
