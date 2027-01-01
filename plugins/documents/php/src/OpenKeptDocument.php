<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;
use Throwable;

/** @extends Action<KeptDocument> */
final class OpenKeptDocument extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Open'))->icon(Icon::Eye)->openable();
    }

    public function handle(KeptDocument $document): ActionResult
    {
        try {
            $contents = $document->contents();
        } catch (Throwable $failure) {
            report($failure);

            return ActionResult::danger(__("The document couldn't be opened. Try again, or tell an administrator."));
        }

        return ActionResult::download(response()->streamDownload(function () use ($contents): void {
            echo $contents;
        }, $document->name, ['Content-Type' => 'application/pdf']));
    }
}
