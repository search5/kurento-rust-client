<xsl:stylesheet version="3.0"
  xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
  xmlns:xs="http://www.w3.org/2001/XMLSchema"
  xmlns:map="http://www.w3.org/2005/xpath-functions/map"
  xmlns:array="http://www.w3.org/2005/xpath-functions/array"
  xmlns:kmd="http://kurento.org/kmd"
  expand-text="yes">

<!-- ============================================================
     Named template: rs-event
     Generates an event struct for a top-level event definition.
     ============================================================ -->
<xsl:template name="rs-event">
  <xsl:param name="evt" as="map(*)"/>
  <xsl:param name="module_name" as="xs:string"/>
  <xsl:param name="remote_names" as="xs:string*"/>

  <xsl:variable name="doc" select="if (map:contains($evt, 'doc')) then string($evt?doc) else ''"/>

  <xsl:text>###FILE:{kmd:snake(string($evt?name))}_event.rs###&#xA;</xsl:text>
  <xsl:text>// AUTO-GENERATED from {$module_name}.kmd.json — do not edit manually&#xA;</xsl:text>
  <xsl:text>use serde::{{Deserialize, Serialize}};&#xA;</xsl:text>
  <xsl:text>#[allow(unused_imports)]&#xA;</xsl:text>
  <xsl:text>use super::*;&#xA;&#xA;</xsl:text>

  <xsl:if test="$doc != ''">
    <xsl:value-of select="kmd:rsdoc($doc, '')"/>
  </xsl:if>
  <xsl:text>#[allow(non_camel_case_types)]&#xA;</xsl:text>
  <xsl:text>#[derive(Debug, Clone, Serialize, Deserialize)]&#xA;</xsl:text>
  <xsl:text>pub struct {$evt?name}Event {{&#xA;</xsl:text>
  <xsl:variable name="props" select="$evt?properties"/>
  <xsl:for-each select="1 to array:size($props)">
    <xsl:variable name="p" select="array:get($props, .)"/>
    <xsl:variable name="pdoc" select="if (map:contains($p, 'doc')) then string($p?doc) else ''"/>
    <xsl:variable name="field_name" select="kmd:rs_ident(string($p?name))"/>
    <xsl:variable name="orig_name" select="string($p?name)"/>
    <xsl:if test="$pdoc != ''">
      <xsl:value-of select="kmd:rsdoc($pdoc, '    ')"/>
    </xsl:if>
    <xsl:if test="$field_name != $orig_name">
      <xsl:text>    #[serde(rename = "{$orig_name}")]&#xA;</xsl:text>
    </xsl:if>
    <xsl:text>    pub {$field_name}: {kmd:rs_field_type(string($p?type), $remote_names, false())},&#xA;</xsl:text>
  </xsl:for-each>
  <xsl:text>}}&#xA;</xsl:text>
  <xsl:text>&#xA;###FILE_BOUNDARY###&#xA;</xsl:text>
</xsl:template>

</xsl:stylesheet>
