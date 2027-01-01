<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;

/**
 * Says where an address of the website leads, for whoever answers a visitor whose link no longer works. The address may be
 * pasted whole.
 *
 * @extends ResourceAction<Redirect, CheckLinkInput>
 */
final class CheckLink extends ResourceAction
{
    public function __construct(private readonly Leads $leads) {}

    public function ability(): string
    {
        return 'viewAny';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Check a link'))
            ->icon(Icon::SearchCheck)
            ->schema(CheckLinkInput::class, fn (Columns $input): array => [
                TextInput::make($input->link)->label(__('Link'))->placeholder('https://example.com/an-old-address')->required()->maxLength(2048),
            ])
            ->modalHeading(__('Check a link'))
            ->modalSubmitActionLabel(__('Check'));
    }

    public function handle(CheckLinkInput $input): ActionResult
    {
        $path = Address::pathOf($input->link);
        $lead = $this->leads->of($path);

        return match (true) {
            $lead->isBroken => ActionResult::danger(__(':path has a redirect that leads back to itself', ['path' => $path])),
            $lead->redirect === null => ActionResult::notify(Notification::make(__(':path has no redirect', ['path' => $path]))->status(Status::Info)),
            default => ActionResult::success(__(':path leads to :to, with a :code', ['path' => $path, 'to' => (string) $lead->address, 'code' => (string) $lead->redirect->status->code()])),
        };
    }
}
