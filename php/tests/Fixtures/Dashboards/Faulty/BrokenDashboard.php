<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards\Faulty;

use Halogen\Action\Page;
use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Dashboards\PendingComments;
use Halogen\Tests\Fixtures\Dashboards\Visitors;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends Dashboard<BrokenFilters> */
final class BrokenDashboard extends Dashboard
{
    protected string $filters = BrokenFilters::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function filtersForm(Columns $filters): Form
    {
        return Form::make([
            TextInput::make($filters->limit)->integer()->required()->afterStateUpdated(fn (FormState $state) => null),
            FileUpload::make($filters->cover)->disk('public'),
            Select::relationship((new Columns(Post::class))->author->name)->createOptionForm(),
        ]);
    }

    public function columns(): array
    {
        return ['default' => 0, 'md' => 2];
    }

    public function widgets(): array
    {
        return [PendingComments::make()->on(Page::View), PendingComments::make()->visibleFor('see-comments')];
    }

    public function withoutPanelWidgets(): array
    {
        return [Visitors::class];
    }
}
