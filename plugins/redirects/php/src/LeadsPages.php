<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Illuminate\Validation\ValidationException;

/** Leads a missing page to another address, which takes it off the list. */
trait LeadsPages
{
    public function __construct(private readonly Leads $leads) {}

    public function ability(): string
    {
        return 'update';
    }

    /**
     * @param  Definition<MissingPage, AddRedirectInput>  $action
     * @return Definition<MissingPage, AddRedirectInput>
     */
    private function asks(Definition $action, string $label): Definition
    {
        return $action->label($label)
            ->icon(Icon::CornerDownRight)
            ->schema(AddRedirectInput::class, fn (Columns $input): array => [RedirectFields::leadsTo($input->to_path), RedirectFields::status($input->status)])
            ->modalHeading($label)
            ->modalSubmitActionLabel(__('Add a redirect'));
    }

    private function add(MissingPage $page, AddRedirectInput $input): void
    {
        $this->leads->check(null, $page->path, $input->to_path);
        if (Redirect::query()->where('from_path', $page->path)->exists()) {
            throw ValidationException::withMessages(['to_path' => __('This address has a redirect already.')]);
        }
        Redirect::query()->create(['from_path' => $page->path, 'to_path' => $input->to_path, 'status' => $input->status])->settle();
    }
}
