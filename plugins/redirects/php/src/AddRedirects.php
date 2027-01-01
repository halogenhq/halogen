<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;

/** @extends BulkAction<MissingPage, AddRedirectInput> */
final class AddRedirects extends BulkAction
{
    use LeadsPages;

    public function definition(Definition $action): Definition
    {
        return $this->asks($action, __('Add redirects'))->modalDescription(__('Every selected address leads to the same one.'));
    }

    public function handle(MissingPage $page, AddRedirectInput $input): void
    {
        $this->add($page, $input);
    }
}
