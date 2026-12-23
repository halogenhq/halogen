<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\SubscriberStatus;
use App\Notifications\ConfirmSubscription;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Notifications\Notifiable;

final class Subscriber extends Model
{
    use Notifiable;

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
        $this->notify(new ConfirmSubscription);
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
