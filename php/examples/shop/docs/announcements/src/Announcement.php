<?php

declare(strict_types=1);

namespace Acme\Announcements;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

/** A message to the staff. */
#[UsePolicy(AnnouncementPolicy::class)]
final class Announcement extends Model {}
