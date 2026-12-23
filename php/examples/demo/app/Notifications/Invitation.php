<?php

declare(strict_types=1);

namespace App\Notifications;

use App\Enums\Role;
use App\Models\User;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Notifications\Notification;
use Illuminate\Support\Str;

/** Leads a new colleague to the page where they set their password, which nobody else knows. */
final class Invitation extends Notification implements ShouldQueue
{
    use Queueable;

    public function __construct(private readonly Role $role) {}

    /** Opens the account of a colleague, who joins the title that the admin works in and sets their own password. */
    public static function send(User $colleague): User
    {
        // Nobody knows it.
        $colleague->forceFill(['password' => Str::random(40)])->save();
        $colleague->publications()->attach(app(CurrentTenant::class)->get());
        // The colleague reads no language yet, so the mail is in the admin's.
        $colleague->refresh()->notify(new self($colleague->role)->afterCommit()->locale(app()->getLocale()));

        return $colleague;
    }

    /** @return list<string> */
    public function via(User $colleague): array
    {
        return ['mail'];
    }

    public function toMail(User $colleague): MailMessage
    {
        $link = route('halogen.admin.forgot-password');

        return (new MailMessage)
            ->subject(__("You're invited to The Forge's panel"))
            ->line(__("Hi :name,\n\nYou join The Forge's staff as :role. Set your password at :link with this address, then log in.", ['name' => $colleague->name, 'role' => $this->role->label(), 'link' => $link]));
    }
}
