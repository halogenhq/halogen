<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\Failure;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Runs\ActionFiles;
use Halogen\Schema\Status;
use Halogen\Transfers\TransferFiles;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;

/**
 * What the message of a queued run that made a file posts to. Its page then opens the file or downloads it.
 *
 * @internal
 */
final readonly class ActionFileController
{
    public function store(Request $request, ActionFiles $files, PanelDefinition $panel): RedirectResponse
    {
        Failure::keepsStatus($request);
        if (! $files->open($request->query->getString('file'))) {
            Notification::make(TransferFiles::expired($panel))->status(Status::Danger)->send();
        }

        return redirect()->back(fallback: $panel->url());
    }
}
