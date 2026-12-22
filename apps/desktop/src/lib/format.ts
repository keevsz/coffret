const dateTime = new Intl.DateTimeFormat("es", { dateStyle: "long", timeStyle: "short" });

export const formatDate = (ms: number) => dateTime.format(ms);
