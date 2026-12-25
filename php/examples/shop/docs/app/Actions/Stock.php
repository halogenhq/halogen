<?php

declare(strict_types=1);

namespace Docs\Actions;

use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;

/** @extends Page<NoInput> */
final class Stock extends Page
{
    protected string $data = NoInput::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $page): Form
    {
        return Form::make([]);
    }

    // #region actions/placing-actions/3
    public function headerActions(): array
    {
        return [ArchiveSoldOut::class];
    }
    // #endregion actions/placing-actions/3
}
