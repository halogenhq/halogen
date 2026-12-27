<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\Assert;
use Symfony\Component\HttpFoundation\Response;

/**
 * What the panel answers a write with, which leads back to a page. `assertInvalid()` and `assertValid()` read its errors.
 *
 * @extends TestResponse<Response>
 */
final class PanelResponse extends TestResponse
{
    /**
     * @internal
     *
     * @param  TestResponse<Response>  $response
     */
    public static function of(TestResponse $response): self
    {
        $answer = new self($response->baseResponse, $response->baseRequest);
        $answer->exceptions = $response->exceptions;

        return $answer;
    }

    /** The page that the write leads to holds a toast of the status, with the title where the test gives one. */
    public function assertNotified(Status $status, ?string $title = null): self
    {
        Toasts::assertHas($this->flashed(), $status, $title, FailureCause::of($this));

        return $this;
    }

    /** The page shows the whole message: its status, title, text, color, icon and buttons. */
    public function assertNotification(Notification $notification): self
    {
        Toasts::assertHolds($this->flashed(), $notification, FailureCause::of($this));

        return $this;
    }

    /** The action stopped with a danger message, which keeps its modal open with what the user entered. */
    public function assertActionHalted(): self
    {
        return $this->assertNotified(Status::Danger);
    }

    public function assertNotNotified(): self
    {
        Toasts::assertNone($this->flashed());

        return $this;
    }

    /** Where the button of a toast that runs on the server posts to, such as `restore`. */
    public function toastActionUrl(string $action): string
    {
        $url = $this->toastActions()[$action] ?? null;
        Assert::assertIsString($url, "No toast offers [{$action}] among ".json_encode(array_keys($this->toastActions())).'.'.FailureCause::of($this));

        return $url;
    }

    /** Where the Undo of the run posts to. Send it as the same user, as in `post($response->undoUrl())`. */
    public function undoUrl(): string
    {
        return $this->toastActionUrl('undo');
    }

    /** The signed link that a run of `ImpersonateAction` leads the browser to, where the user starts to act as the other. */
    public function impersonationUrl(): string
    {
        $url = $this->headers->get('X-Inertia-Location') ?? $this->headers->get('Location');
        Assert::assertIsString($url, "The run leads nowhere, with the status {$this->getStatusCode()}.".FailureCause::of($this));

        return $url;
    }

    public function assertNoToastAction(string $action): self
    {
        Assert::assertArrayNotHasKey($action, $this->toastActions(), "A toast offers [{$action}].");

        return $this;
    }

    /** The write went through: it left no error, and no toast of a danger. */
    public function assertSaved(): self
    {
        $toasts = Arr::wrap($this->flashed()['toasts'] ?? []);
        $refusals = array_filter($toasts, fn (mixed $toast): bool => is_array($toast) && ($toast['status'] ?? null) === Status::Danger->value);
        Assert::assertSame([], array_column($refusals, 'title'), 'The panel refused the write.'.FailureCause::of($this));
        $this->assertValid();
        Assert::assertTrue($this->isRedirect() || $this->isSuccessful(), "The write got the status {$this->getStatusCode()}.".FailureCause::of($this));

        return $this;
    }

    /** @return array<array-key, mixed> The URL that each button of the toasts runs, by its name. */
    private function toastActions(): array
    {
        /** @var list<array<string, mixed>> $actions */
        $actions = Arr::flatten(Arr::pluck(Arr::wrap($this->flashed()['toasts'] ?? []), 'actions'), 1);

        return array_column(array_filter($actions), 'runUrl', 'name');
    }

    /** @return array<mixed> */
    private function flashed(): array
    {
        return Arr::wrap(Session::get('inertia.flash_data'));
    }
}
