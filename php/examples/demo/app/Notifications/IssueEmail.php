<?php

declare(strict_types=1);

namespace App\Notifications;

use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Subscriber;
use App\Models\User;
use Halogen\RichContent\RichContentRenderer;
use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Notifications\Notification;
use Illuminate\Support\Str;

/** An issue as a reader receives it, or an editor who tests it: the editor's note, which greets them by name, what the issue leads with, and its stories. */
final class IssueEmail extends Notification implements ShouldQueue
{
    use Queueable;

    public function __construct(public readonly Issue $issue) {}

    /** @return list<string> */
    public function via(Subscriber|User $reader): array
    {
        return ['mail'];
    }

    public function toMail(Subscriber|User $reader): MailMessage
    {
        $lead = $this->issue->lead;
        $mail = (new MailMessage)->subject($this->issue->subject)->greeting($this->issue->subject);
        array_map($mail->line(...), $this->note($reader));
        if ($lead instanceof Post || $lead instanceof Meetup) {
            $mail->line($lead->title);
        }
        foreach ($this->issue->sections as $section) {
            if ($section['type'] === 'story') {
                array_map($mail->line(...), array_filter([$section['data']['title'] ?? null, $section['data']['summary'] ?? null, $section['data']['url'] ?? null]));
            }
        }

        return $mail;
    }

    /** @return list<string> The paragraphs of the note, as plain text. */
    private function note(Subscriber|User $reader): array
    {
        $values = ['first_name' => $reader instanceof User ? Str::before($reader->name, ' ') : $reader->first_name, 'email' => $reader->email];
        $note = RichContentRenderer::make()->mergeTagsUsing(fn (string $tag): string => $values[$tag] ?? '')->toHtml($this->issue->intro);
        $paragraphs = array_map(fn (string $paragraph): string => trim(html_entity_decode(strip_tags($paragraph))), explode('</p>', (string) $note));

        return array_values(array_filter($paragraphs, fn (string $paragraph): bool => $paragraph !== ''));
    }
}
