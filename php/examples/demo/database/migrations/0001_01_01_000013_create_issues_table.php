<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Query\Expression;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('issues', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('publication_id')->constrained()->cascadeOnDelete();
            $table->integer('number');
            $table->string('subject');
            // By the newsletter's language.
            $table->json('preheader')->nullable();
            $table->nullableMorphs('lead');
            $table->text('intro')->nullable();
            // MySQL takes a JSON column's default as an expression alone.
            $table->json('sections')->default(new Expression("('[]')"));
            $table->boolean('track_opens')->default(true);
            $table->string('status')->default('draft');
            $table->timestamp('send_at')->nullable();
            $table->timestamp('sent_at')->nullable();
            // How many readers a sent issue goes to, and how many of them its email has reached.
            $table->integer('readers')->nullable();
            $table->integer('reached')->nullable();
            $table->timestamps();

            $table->unique(['publication_id', 'number']);
            $table->index(['publication_id', 'send_at']);
            $table->index(['publication_id', 'sent_at']);
        });
    }
};
