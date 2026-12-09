import { readdirSync } from "fs";
import z from "zod";

const eventSchema = z.object({
  event: z.string(),
  timestamp: z.string().transform(a => new Date(a)),
}).catchall(z.unknown());

const jsonCodec = <T extends z.core.$ZodType>(schema: T) =>
  z.codec(z.string(), schema, {
    decode: (jsonString, ctx) => {
      try {
        return JSON.parse(jsonString);
      } catch (err: any) {
        ctx.issues.push({
          code: "invalid_format",
          format: "json",
          input: jsonString,
          message: err.message,
        });
        return z.NEVER;
      }
    },
    encode: (value) => JSON.stringify(value),
  });

const entries = readdirSync("../../test-files/journals");

const records = await Promise.all(
  entries
    .map(async (file) => {
      const contents = await Bun.file(`../../test-files/journals/${file}`)
        .text();

      const lines = contents.split("\n")
        .filter(Boolean);

      for (const line of lines) {
        const a = jsonCodec(eventSchema).safeDecode(line.trim());

        if (a.error) {
          console.log(line, a.error);
          continue;
        }


      }

      return lines;
    })
);

console.log(records.flat());