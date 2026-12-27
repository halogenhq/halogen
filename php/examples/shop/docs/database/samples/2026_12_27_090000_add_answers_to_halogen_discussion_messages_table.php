<?php

declare(strict_types=1);

// #region upgrade/0-9/discussion-answers
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('halogen_discussion_messages', function (Blueprint $table): void {
            $table->ulid('answers_id')->nullable();
            $table->string('answer_status', 16)->nullable();
            $table->json('answer_read')->nullable();
        });
    }

    public function down(): void
    {
        Schema::table('halogen_discussion_messages', function (Blueprint $table): void {
            $table->dropColumn(['answers_id', 'answer_status', 'answer_read']);
        });
    }
};
// #endregion upgrade/0-9/discussion-answers
