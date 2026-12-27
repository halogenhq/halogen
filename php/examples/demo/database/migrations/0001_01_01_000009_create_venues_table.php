<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Query\Expression;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        // MySQL takes a JSON column's default as an expression alone.
        $emptyList = new Expression("('[]')");

        Schema::create('venues', function (Blueprint $table) use ($emptyList): void {
            $table->id();
            $table->string('name')->index();
            $table->string('address');
            $table->string('city')->index();
            $table->string('country_code', 2);
            $table->string('postal_code')->nullable();
            $table->string('phone')->nullable();
            $table->string('website')->nullable();
            $table->integer('capacity')->index();
            $table->json('amenities')->default($emptyList);
            $table->json('details')->default($emptyList);
            $table->json('photos')->default($emptyList);
            $table->double('latitude')->nullable();
            $table->double('longitude')->nullable();
            $table->timestamps();
        });
    }
};
