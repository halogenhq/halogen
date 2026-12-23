<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\UserNotifications;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;

/** @internal */
final readonly class DatabaseNotificationController
{
    public function __construct(private UserNotifications $notifications, private PanelDefinition $panel) {}

    public function update(Request $request): RedirectResponse
    {
        ['read' => $isRead] = $request->validate(['read' => ['required', 'boolean']]);
        $notification = $this->notifications->find($this->user(), $this->id($request));
        $isRead ? $notification->markAsRead() : $notification->markAsUnread();

        return $this->back();
    }

    public function destroy(Request $request): RedirectResponse
    {
        $this->notifications->find($this->user(), $this->id($request))->delete();

        return $this->back();
    }

    public function readAll(): RedirectResponse
    {
        $this->notifications->of($this->user())->whereNull('read_at')->update(['read_at' => now()]);

        return $this->back();
    }

    public function clear(): RedirectResponse
    {
        $this->notifications->of($this->user())->delete();

        return $this->back();
    }

    private function id(Request $request): string
    {
        $id = $request->route('notification');

        return is_string($id) ? $id : '';
    }

    private function user(): Authenticatable
    {
        return Auth::user() ?? abort(401);
    }

    private function back(): RedirectResponse
    {
        return redirect()->back(303, fallback: $this->panel->url());
    }
}
