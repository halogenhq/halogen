<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Action\ActionResult;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;

/** @extends FormAction<SettingsData> */
final class Shout extends FormAction
{
    protected string $model = SettingsData::class;

    public function handle(FormState $state, Columns $columns): ?ActionResult
    {
        $state->set($columns->name, mb_strtoupper((string) $state->get($columns->name)));

        return null;
    }
}
