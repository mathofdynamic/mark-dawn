/** "جلسه.md" keeps its extension on the right, as in Explorer, in both interface languages. */
export function FileName({ name }: { name: string }) {
  const cut = /\.(md|markdown|mdown|mkd|txt)$/i.exec(name)?.index ?? name.length
  return <span dir="ltr" class="filename"><bdi>{name.slice(0, cut)}</bdi><i>{name.slice(cut)}</i></span>
}
