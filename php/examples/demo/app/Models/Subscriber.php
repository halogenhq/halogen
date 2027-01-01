<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\SubscriberStatus;
use App\Mail\ConfirmSubscription;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Facades\Mail;

final class Subscriber extends Model
{
    use Notifiable;

    // The column's default, which a reader of a sheet without languages has before the model is read again.
    protected $attributes = ['locale' => 'en'];

    /** @return BelongsTo<Publication, $this> */
    public function publication(): BelongsTo
    {
        return $this->belongsTo(Publication::class);
    }

    /** The newsletters that a reader picks among. */
    public const array EDITIONS = [
        'weekly' => 'The Weekly Forge',
        'releases' => 'Release notes',
        'events' => 'Meetups and events',
        'careers' => 'Careers',
    ];

    /** Mails the link that confirms the reader's address. */
    public function sendConfirmation(): void
    {
        Mail::to($this)->locale($this->locale)->queue(ConfirmSubscription::for($this));
    }

    protected function casts(): array
    {
        return [
            'status' => SubscriberStatus::class,
            'interests' => 'array',
            'confirmed_at' => 'datetime',
        ];
    }
}
