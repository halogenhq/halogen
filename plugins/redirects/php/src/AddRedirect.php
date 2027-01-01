<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;

/** @extends Action<MissingPage, AddRedirectInput> */
final class AddRedirect extends Action
{
    use LeadsPages;

    public function definition(Definition $action): Definition
    {
        return $this->asks($action, __('Add a redirect'));
    }

    public function handle(MissingPage $page, AddRedirectInput $input): ActionResult
    {
        $this->add($page, $input);

        return ActionResult::success(__(':path leads to :to', ['path' => $page->path, 'to' => $input->to_path]));
    }
}
