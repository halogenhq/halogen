<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Meetup;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Support\Facades\Http;

/**
 * Asks an online meetup's stream whether it answers, before the organiser shares its address.
 *
 * @extends FormAction<Meetup>
 */
final class TestStream extends FormAction
{
    protected string $model = Meetup::class;

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Test stream'))->rateLimit(Limit::perMinute(10));
    }

    public function handle(FormState $state, Columns $columns): ActionResult
    {
        $address = $state->get($columns->stream_url);
        abort_if($address === null || ! str_starts_with($address, 'https://'), 422, __("Enter the stream's https:// address first."));

        return $this->answers($address)
            ? ActionResult::success(__('The stream answers.'))
            : ActionResult::notify(Notification::make(__("The stream doesn't answer. Check its address, or start the broadcast."))->status(Status::Warning));
    }

    private function answers(string $address): bool
    {
        try {
            return Http::timeout(5)->head($address)->successful();
        } catch (ConnectionException) {
            return false;
        }
    }
}
